//! Signed socket creation and reconnecting socket ownership.
use super::session::{SessionIdentity, SessionStore};
use crate::{retry, ClientEvent, ConnectionInfo, ConnectionState, TikTokError};
use std::sync::Arc;

pub(in super::super) struct ManagedConnection {
    pub(in super::super) connection: Option<ttl_live_ws::LiveConnection>,
    pub(in super::super) backend: Arc<dyn ttl_sign_core::SignerBackend>,
    pub(in super::super) bundle: String,
    pub(in super::super) preset: ttl_sign_core::Preset,
    pub(in super::super) session: SessionIdentity,
    pub(in super::super) sessions: SessionStore,
    pub(in super::super) session_refresh_attempted: bool,
    pub(in super::super) room_id: String,
    pub(in super::super) retry: retry::RetryContext,
    pub(in super::super) info: ConnectionInfo,
}

impl ManagedConnection {
    pub(in super::super) async fn next_message(
        &mut self,
    ) -> Option<Result<ttl_live_ws::LiveMessage, TikTokError>> {
        loop {
            let current = self.connection.as_mut()?;
            let cause = match current.next_message().await {
                Some(Ok(message)) => {
                    self.session_refresh_attempted = false;
                    return Some(Ok(message));
                }
                Some(Err(error)) => TikTokError::from_socket(error),
                None => TikTokError::RetryableTransport("socket closed".into()),
            };
            self.connection.take();
            let mut cause = cause;
            if matches!(cause, TikTokError::SessionExpired) {
                match self.refresh_guest_backend().await {
                    Ok(()) => {
                        tracing::info!(room_id = %self.room_id, "TikTok guest session refreshed after socket rejection");
                        cause = TikTokError::RetryableTransport(
                            "guest session refreshed; reopening socket".to_owned(),
                        );
                    }
                    Err(error) if !matches!(error, TikTokError::SessionExpired) => cause = error,
                    Err(_) => {}
                }
            }
            if !matches!(
                cause,
                TikTokError::RetryableTransport(_) | TikTokError::RateLimited { .. }
            ) {
                return Some(Err(cause));
            }
            match self.reopen(cause).await {
                Ok(()) => {}
                Err(error) => {
                    if matches!(error, TikTokError::SessionExpired) {
                        match self.refresh_guest_backend().await {
                            Ok(()) => {
                                tracing::info!(room_id = %self.room_id, "TikTok guest session refreshed after reconnect rejection");
                                match self
                                    .reopen(TikTokError::RetryableTransport(
                                        "guest session refreshed; reopening socket".to_owned(),
                                    ))
                                    .await
                                {
                                    Ok(()) => {}
                                    Err(error) => return Some(Err(error)),
                                }
                            }
                            Err(refresh_error)
                                if !matches!(refresh_error, TikTokError::SessionExpired) =>
                            {
                                return Some(Err(refresh_error));
                            }
                            Err(_) => return Some(Err(error)),
                        }
                    } else {
                        return Some(Err(error));
                    }
                }
            }
        }
    }

    async fn reopen(&mut self, cause: TikTokError) -> Result<(), TikTokError> {
        let mut first = Some(cause);
        let connection = self
            .retry
            .run(|| {
                let initial = first.take();
                let backend = &self.backend;
                let room_id = &self.room_id;
                async move {
                    if let Some(error) = initial {
                        Err(error)
                    } else {
                        open_socket(backend.as_ref(), room_id).await
                    }
                }
            })
            .await?;
        self.connection = Some(connection);
        self.session_refresh_attempted = false;
        self.retry
            .state
            .transition(self.retry.generation, ConnectionState::Connected);
        self.retry.events.send(
            self.retry.generation,
            ClientEvent::Connected(self.info.clone()),
        );
        Ok(())
    }

    async fn refresh_guest_backend(&mut self) -> Result<(), TikTokError> {
        let Some(generation) = self.session.guest_generation() else {
            return Err(TikTokError::SessionExpired);
        };
        if self.session_refresh_attempted {
            return Err(TikTokError::SessionExpired);
        }
        self.session_refresh_attempted = true;
        self.session = self
            .retry
            .run(|| self.sessions.refresh_guest(generation))
            .await?;
        self.backend = build_backend(&self.bundle, &self.preset, &self.session).await?;
        Ok(())
    }

    pub(in super::super) async fn close(mut self) {
        if let Some(connection) = self.connection.take() {
            connection.close().await;
        }
    }
}

pub(in super::super) async fn build_backend(
    bundle: &str,
    preset: &ttl_sign_core::Preset,
    session: &SessionIdentity,
) -> Result<Arc<dyn ttl_sign_core::SignerBackend>, TikTokError> {
    let profile = ttl_sign_embedded::Profile {
        user_agent: Some(preset.user_agent()),
        cookie: Some(session.cookie_string()),
        ..ttl_sign_embedded::Profile::default()
    };
    let bundle = bundle.to_owned();
    let signer = tokio::task::spawn_blocking(move || {
        ttl_sign_embedded::EmbeddedSigner::new(bundle, profile)
            .map_err(|error| TikTokError::Signer(error.to_string()))
    })
    .await
    .map_err(|error| TikTokError::Task(error.to_string()))??;
    let backend = ttl_sign_headless::HeadlessBackend::new(
        ttl_sign_headless::HeadlessConfig::new(preset.clone(), session.cookies().clone()),
        Box::new(signer),
    )
    .map_err(|error| TikTokError::Signer(error.to_string()))?;
    Ok(Arc::new(backend))
}

// Only the application retries. Every attempt asks the upstream signer for a
// fresh URL; the SDK still owns framing, ACKs, heartbeats, and socket cleanup.
pub(in super::super) async fn open_socket(
    backend: &dyn ttl_sign_core::SignerBackend,
    room_id: &str,
) -> Result<ttl_live_ws::LiveConnection, TikTokError> {
    let signed = match backend
        .transport(ttl_sign_core::TransportRequest::new(room_id))
        .await
    {
        ttl_sign_core::SignOutcome::Ok(signed) => signed,
        ttl_sign_core::SignOutcome::Rejected(ttl_sign_core::RejectReason::HttpStatus(429)) => {
            return Err(TikTokError::RateLimited { retry_after: None })
        }
        ttl_sign_core::SignOutcome::Rejected(ttl_sign_core::RejectReason::HttpStatus(
            status @ 500..=599,
        )) => {
            return Err(TikTokError::RetryableTransport(format!(
                "signing endpoint returned HTTP {status}"
            )))
        }
        ttl_sign_core::SignOutcome::Rejected(reason) => {
            return Err(TikTokError::Signer(reason.to_string()))
        }
        ttl_sign_core::SignOutcome::Transport(ttl_sign_core::SignError::Transport(message)) => {
            return Err(TikTokError::RetryableTransport(message))
        }
        ttl_sign_core::SignOutcome::Transport(error) => {
            return Err(TikTokError::Signer(error.to_string()))
        }
    };
    ttl_live_ws::LiveConnection::open_uri(
        &signed.signed_url,
        &signed.cookies,
        &signed.user_agent,
        "",
        &ttl_live_ws::ConnectConfig::default(),
    )
    .await
    .map_err(TikTokError::from_socket)
}
