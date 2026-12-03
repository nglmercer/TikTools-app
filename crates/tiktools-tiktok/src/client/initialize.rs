//! Session, room, signer and initial socket setup for one owned generation.
use super::{
    bundle::load_signing_bundle,
    config::default_preset,
    metadata::{clean_unique_id, gift_info, verified_room_creator},
    session::{resolve_session, SessionIdentity, SessionStore},
    socket::build_backend,
};
use crate::{
    lifecycle, open_socket, retry, ConnectRequest, ConnectionInfo, ManagedConnection,
    NativeTikTokConfig, TikTokError,
};
use std::time::Duration;

pub(in super::super) async fn initialize_connection(
    config: NativeTikTokConfig,
    request: ConnectRequest,
    retry: retry::RetryContext,
    sessions: SessionStore,
) -> Result<(ManagedConnection, ConnectionInfo), TikTokError> {
    let unique_id = clean_unique_id(&request.unique_id).ok_or(TikTokError::InvalidCreator)?;
    tracing::info!(creator = %unique_id, requested_room = ?request.room_id, "starting native TikTok connection");
    let mut session = retry
        .run(|| resolve_session(&request.session_cookie, &sessions))
        .await?;
    tracing::debug!(creator = %unique_id, guest = session.guest_generation().is_some(), "TikTok session resolved");
    let preset = default_preset();
    let mut discovery = build_discovery(&preset, &session)?;

    let lookup = match request
        .room_id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
    {
        Some(room_id) => {
            if !ttl_sign_core::room::is_usable_room_id(room_id) {
                return Err(TikTokError::Discovery("room id is invalid".to_owned()));
            }
            None
        }
        None => {
            let mut lookup = retry
                .run(|| async {
                    discovery
                        .room_lookup(&unique_id)
                        .await
                        .map_err(TikTokError::from_discovery)
                })
                .await;
            if matches!(lookup, Err(TikTokError::SessionExpired))
                && session.guest_generation().is_some()
            {
                discovery =
                    refresh_guest_discovery(&sessions, &mut session, &preset, &retry).await?;
                lookup = retry
                    .run(|| async {
                        discovery
                            .room_lookup(&unique_id)
                            .await
                            .map_err(TikTokError::from_discovery)
                    })
                    .await;
            }
            Some(lookup?)
        }
    };
    if let Some(lookup) = lookup.as_ref() {
        if !lookup.is_live() {
            tracing::info!(creator = %unique_id, status = lookup.status, "TikTok creator is offline");
            return Err(TikTokError::CreatorOffline);
        }
    }
    let room_id = request
        .room_id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| lookup.as_ref().map(|room| room.room_id.clone()))
        .ok_or_else(|| TikTokError::Discovery("TikTok did not return a room id".to_owned()))?;
    tracing::info!(creator = %unique_id, room_id = %room_id, "TikTok room resolved");

    // Metadata and gifts are useful but should not make a valid socket
    // unavailable when one of TikTok's JSON endpoints is temporarily
    // refused. The stream itself remains the source of live events.
    let mut room_info_result = lifecycle::interruptible(&retry.stop, async {
        discovery
            .room_info(&room_id)
            .await
            .map_err(TikTokError::from_discovery)
    })
    .await;
    if matches!(room_info_result, Err(TikTokError::SessionExpired))
        && session.guest_generation().is_some()
    {
        discovery = refresh_guest_discovery(&sessions, &mut session, &preset, &retry).await?;
        room_info_result = lifecycle::interruptible(&retry.stop, async {
            discovery
                .room_info(&room_id)
                .await
                .map_err(TikTokError::from_discovery)
        })
        .await;
    }
    let room_info = match room_info_result {
        Ok(info) => Some(info),
        Err(TikTokError::RateLimited { retry_after }) => {
            retry
                .cooldown
                .extend(retry_after.unwrap_or(Duration::from_secs(30)))
                .await;
            None
        }
        Err(TikTokError::Task(message)) => return Err(TikTokError::Task(message)),
        Err(_) => None,
    };
    retry.run(|| async { Ok(()) }).await?;
    let mut gifts_result = lifecycle::interruptible(&retry.stop, async {
        discovery
            .gift_list(&room_id)
            .await
            .map_err(TikTokError::from_discovery)
    })
    .await;
    if matches!(gifts_result, Err(TikTokError::SessionExpired))
        && session.guest_generation().is_some()
    {
        discovery = refresh_guest_discovery(&sessions, &mut session, &preset, &retry).await?;
        gifts_result = lifecycle::interruptible(&retry.stop, async {
            discovery
                .gift_list(&room_id)
                .await
                .map_err(TikTokError::from_discovery)
        })
        .await;
    }
    let gifts = match gifts_result {
        Ok(gifts) => gifts,
        Err(TikTokError::RateLimited { retry_after }) => {
            retry
                .cooldown
                .extend(retry_after.unwrap_or(Duration::from_secs(30)))
                .await;
            Vec::new()
        }
        Err(TikTokError::Task(message)) => return Err(TikTokError::Task(message)),
        Err(_) => Vec::new(),
    };
    tracing::debug!(room_id = %room_id, gifts = gifts.len(), "TikTok room metadata loaded");
    let bundle = retry.run(|| load_signing_bundle(&config)).await?;
    tracing::debug!(room_id = %room_id, "TikTok signing bundle loaded");
    let mut backend = build_backend(&bundle, &preset, &session).await?;
    let mut connection_result = retry.run(|| open_socket(backend.as_ref(), &room_id)).await;
    if matches!(connection_result, Err(TikTokError::SessionExpired))
        && session.guest_generation().is_some()
    {
        let generation = session
            .guest_generation()
            .expect("checked guest generation");
        session = retry.run(|| sessions.refresh_guest(generation)).await?;
        backend = build_backend(&bundle, &preset, &session).await?;
        connection_result = retry.run(|| open_socket(backend.as_ref(), &room_id)).await;
    }
    let connection = connection_result?;
    tracing::info!(room_id = %room_id, "TikTok live WebSocket connected");

    let verified_creator =
        verified_room_creator(&unique_id, &room_id, room_info.as_ref(), lookup.as_ref());
    let info = ConnectionInfo {
        unique_id: verified_creator.clone().unwrap_or_else(|| {
            room_info
                .as_ref()
                .and_then(|info| {
                    (!info.owner.unique_id.is_empty()).then(|| info.owner.unique_id.clone())
                })
                .or_else(|| lookup.as_ref().map(|room| room.unique_id.clone()))
                .unwrap_or_else(|| unique_id.clone())
        }),
        verified_creator,
        room_id: room_id.clone(),
        title: room_info
            .as_ref()
            .map(|info| info.title.clone())
            .filter(|title| !title.is_empty())
            .or_else(|| lookup.as_ref().map(|room| room.title.clone()))
            .unwrap_or_default(),
        nickname: room_info
            .as_ref()
            .map(|info| info.owner.nickname.clone())
            .filter(|nickname| !nickname.is_empty())
            .or_else(|| lookup.as_ref().map(|room| room.nickname.clone()))
            .unwrap_or_else(|| unique_id.clone()),
        avatar_url: room_info
            .as_ref()
            .map(|info| info.owner.avatar_url.clone())
            .filter(|url| !url.is_empty()),
        viewers: room_info
            .as_ref()
            .map(|info| info.viewer_count)
            .unwrap_or_default(),
        total_users: room_info
            .as_ref()
            .map(|info| info.total_viewers)
            .unwrap_or_default(),
        gifts: gifts.into_iter().map(gift_info).collect(),
    };

    Ok((
        ManagedConnection {
            connection: Some(connection),
            backend,
            bundle,
            preset,
            session,
            sessions,
            session_refresh_attempted: false,
            room_id,
            retry,
            info: info.clone(),
        },
        info,
    ))
}

fn build_discovery(
    preset: &ttl_sign_core::Preset,
    session: &SessionIdentity,
) -> Result<ttl_live_discovery::DiscoveryClient, TikTokError> {
    Ok(ttl_live_discovery::DiscoveryClient::new(preset)
        .map_err(TikTokError::from_discovery)?
        .with_session(session.cookie_string()))
}

async fn refresh_guest_discovery(
    sessions: &SessionStore,
    session: &mut SessionIdentity,
    preset: &ttl_sign_core::Preset,
    retry: &retry::RetryContext,
) -> Result<ttl_live_discovery::DiscoveryClient, TikTokError> {
    let generation = session
        .guest_generation()
        .ok_or(TikTokError::SessionExpired)?;
    *session = retry.run(|| sessions.refresh_guest(generation)).await?;
    tracing::info!("TikTok guest session refreshed after discovery rejection");
    build_discovery(preset, session)
}
