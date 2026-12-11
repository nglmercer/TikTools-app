//! Read-only room browsing/discovery and the boxed public client adapter.
use super::{
    config::default_preset, errors::session_failure, metadata::clean_unique_id,
    session::resolve_session,
};
use crate::{
    discovery, BoxFuture, ConnectRequest, ConnectionInfo, DiscoveryResult, NativeTikTokClient,
    TikTokClient, TikTokError,
};
use std::time::Duration;

impl NativeTikTokClient {
    /// Reuses the SDK's unsigned, browser-free room lookup. Offline is a
    /// normal observation; transport/auth failures remain errors.
    pub async fn creator_live_room(&self, creator: &str) -> Result<Option<String>, TikTokError> {
        self.check_cooldown().await?;
        let creator = clean_unique_id(creator).ok_or(TikTokError::InvalidCreator)?;
        let discovery = ttl_live_discovery::DiscoveryClient::new(&default_preset())
            .map_err(TikTokError::from_discovery)?;
        match discovery.room_lookup(&creator).await {
            Ok(room) => Ok(room.is_live().then_some(room.room_id)),
            Err(ttl_live_discovery::DiscoveryError::NoRoom(_)) => Ok(None),
            Err(error) => {
                let error = TikTokError::from_discovery(error);
                self.remember_failure(&error).await;
                Err(error)
            }
        }
    }

    /// Browse one page of currently-live rooms without connecting. Read-only
    /// and guest-capable: an empty cookie falls through to the guest session.
    /// The caller controls pagination and selects a creator explicitly.
    pub async fn live_channels_page(
        &self,
        session_cookie: &str,
        keyword: &str,
        offset: usize,
    ) -> Result<Vec<discovery::LiveRoom>, discovery::DiscoveryFailure> {
        self.check_cooldown().await.map_err(session_failure)?;
        let mut session = match resolve_session(session_cookie, &self.sessions).await {
            Ok(cookies) => cookies,
            Err(error) => {
                self.remember_failure(&error).await;
                return Err(session_failure(error));
            }
        };
        let preset = default_preset();
        let mut client = ttl_live_discovery::DiscoveryClient::new(&preset)
            .map_err(discovery::failure_from_error)?
            .with_session(session.cookie_string());
        let mut result = client.live_channels_page(keyword, offset).await;
        let session_expired = match &result {
            Err(ttl_live_discovery::DiscoveryError::Refused(text)) => {
                discovery::is_session_refusal(text)
            }
            Err(ttl_live_discovery::DiscoveryError::EmptyResponse) => true,
            _ => false,
        };
        if session_expired {
            if let Some(generation) = session.guest_generation() {
                match self.sessions.refresh_guest(generation).await {
                    Ok(refreshed) => {
                        session = refreshed;
                        client = ttl_live_discovery::DiscoveryClient::new(&preset)
                            .map_err(discovery::failure_from_error)?
                            .with_session(session.cookie_string());
                        result = client.live_channels_page(keyword, offset).await;
                    }
                    Err(error) => return Err(session_failure(error)),
                }
            }
        }
        match result {
            Ok(rooms) => Ok(rooms
                .into_iter()
                .map(discovery::live_room_from_upstream)
                .collect()),
            Err(error) => {
                let failure = discovery::failure_from_error(error);
                if failure.kind == discovery::DiscoveryFailureKind::RateLimited {
                    self.cooldown.extend(Duration::from_secs(30)).await;
                }
                Err(failure)
            }
        }
    }
}

impl TikTokClient for NativeTikTokClient {
    fn connect<'a>(
        &'a self,
        request: ConnectRequest,
    ) -> BoxFuture<'a, Result<ConnectionInfo, TikTokError>> {
        Box::pin(self.connect_native(request))
    }

    fn disconnect<'a>(&'a self) -> BoxFuture<'a, Result<(), TikTokError>> {
        Box::pin(self.disconnect_native())
    }

    fn discover<'a>(
        &'a self,
        request: ConnectRequest,
    ) -> BoxFuture<'a, Result<DiscoveryResult, TikTokError>> {
        Box::pin(async move {
            self.check_cooldown().await?;
            let unique_id =
                clean_unique_id(&request.unique_id).ok_or(TikTokError::InvalidCreator)?;
            let mut session = resolve_session(&request.session_cookie, &self.sessions).await?;
            let preset = default_preset();
            let mut client = ttl_live_discovery::DiscoveryClient::new(&preset)
                .map_err(TikTokError::from_discovery)?
                .with_session(session.cookie_string());
            let mut lookup_result = client
                .room_lookup(&unique_id)
                .await
                .map_err(TikTokError::from_discovery);
            if matches!(lookup_result, Err(TikTokError::SessionExpired)) {
                if let Some(generation) = session.guest_generation() {
                    session = self.sessions.refresh_guest(generation).await?;
                    client = ttl_live_discovery::DiscoveryClient::new(&preset)
                        .map_err(TikTokError::from_discovery)?
                        .with_session(session.cookie_string());
                    lookup_result = client
                        .room_lookup(&unique_id)
                        .await
                        .map_err(TikTokError::from_discovery);
                }
            }
            let lookup = lookup_result?;
            let creator = client
                .room_info(&lookup.room_id)
                .await
                .ok()
                .and_then(|info| serde_json::to_value(info).ok());
            Ok(DiscoveryResult {
                room_id: Some(lookup.room_id),
                title: Some(lookup.title),
                creator,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn room_info_serializes_to_the_existing_camel_case_discovery_contract() {
        let info = ttl_sign_core::room::RoomInfo {
            room_id: "room".to_owned(),
            title: "title".to_owned(),
            status: 2,
            create_time: 10,
            viewer_count: 20,
            total_viewers: 30,
            like_count: 40,
            comment_count: 50,
            share_count: 60,
            follow_count: 70,
            cover_url: "cover".to_owned(),
            share_url: "share".to_owned(),
            owner: ttl_sign_core::room::RoomOwner {
                id: "id".to_owned(),
                unique_id: "creator".to_owned(),
                nickname: "Creator".to_owned(),
                sec_uid: "sec".to_owned(),
                avatar_url: "avatar".to_owned(),
                follower_count: 80,
                following_count: 90,
            },
        };
        let value = serde_json::to_value(info).unwrap();
        assert_eq!(value["roomId"], "room");
        assert_eq!(value["createTime"], 10);
        assert_eq!(value["viewerCount"], 20);
        assert_eq!(value["totalViewers"], 30);
        assert_eq!(value["owner"]["uniqueId"], "creator");
        assert_eq!(value["owner"]["secUid"], "sec");
        assert_eq!(value["owner"]["followerCount"], 80);
        assert!(value.get("room_id").is_none());
        assert!(value["owner"].get("unique_id").is_none());
    }
}
