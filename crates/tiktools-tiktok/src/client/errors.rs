//! Discovery/socket error classification and browse failure projection.
use crate::{discovery, TikTokError};

impl TikTokError {
    pub(in super::super) fn from_discovery(error: ttl_live_discovery::DiscoveryError) -> Self {
        use ttl_live_discovery::DiscoveryError;
        match &error {
            DiscoveryError::Status { status: 429 } => Self::RateLimited { retry_after: None },
            DiscoveryError::Transport(_) | DiscoveryError::Status { status: 500..=599 } => {
                Self::RetryableTransport(error.to_string())
            }
            DiscoveryError::Refused(text) if discovery::is_rate_limit_refusal(text) => {
                Self::RateLimited { retry_after: None }
            }
            DiscoveryError::Refused(text) if discovery::is_session_refusal(text) => {
                Self::SessionExpired
            }
            DiscoveryError::Refused(text) if discovery::is_challenge_refusal(text) => {
                Self::ChallengeRequired
            }
            DiscoveryError::UserNotFound(_) => Self::CreatorNotFound,
            DiscoveryError::NoRoom(_) => Self::CreatorOffline,
            DiscoveryError::EmptyResponse => Self::SessionExpired,
            _ => Self::Discovery(error.to_string()),
        }
    }

    pub(in super::super) fn from_socket(error: ttl_live_ws::WsError) -> Self {
        use ttl_live_ws::WsError;
        match &error {
            WsError::HttpStatus(429) => Self::RateLimited { retry_after: None },
            WsError::HttpStatus(401 | 403) => Self::SessionExpired,
            WsError::Transport(_) | WsError::Closed(_) | WsError::HttpStatus(500..=599) => {
                Self::RetryableTransport(error.to_string())
            }
            _ => Self::Transport(error.to_string()),
        }
    }
}

/// Classify a session-resolution failure for the LIVE browse path. A missing
/// guest identity is an authentication problem; anything else is transport.
pub(in super::super) fn session_failure(error: TikTokError) -> discovery::DiscoveryFailure {
    let kind = match &error {
        TikTokError::EmptySession
        | TikTokError::SessionExpired
        | TikTokError::ChallengeRequired => discovery::DiscoveryFailureKind::AuthRequired,
        TikTokError::RateLimited { .. } => discovery::DiscoveryFailureKind::RateLimited,
        _ => discovery::DiscoveryFailureKind::Transport,
    };
    discovery::DiscoveryFailure {
        kind,
        message: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::TikTokError;
    use ttl_live_discovery::DiscoveryError;

    #[test]
    fn discovery_refusals_have_stable_session_classifications() {
        assert!(matches!(
            TikTokError::from_discovery(DiscoveryError::Refused(
                "status_code=2483: Please login your account first".to_owned()
            )),
            TikTokError::SessionExpired
        ));
        assert!(matches!(
            TikTokError::from_discovery(DiscoveryError::Refused(
                "status_code=20003: session expired".to_owned()
            )),
            TikTokError::SessionExpired
        ));
        assert!(matches!(
            TikTokError::from_discovery(DiscoveryError::Refused(
                "status_code=10401: captcha challenge required".to_owned()
            )),
            TikTokError::ChallengeRequired
        ));
        assert!(matches!(
            TikTokError::from_discovery(DiscoveryError::EmptyResponse),
            TikTokError::SessionExpired
        ));
    }

    #[test]
    fn creator_lookup_outcomes_are_not_generic_discovery_failures() {
        assert!(matches!(
            TikTokError::from_discovery(DiscoveryError::UserNotFound("missing".to_owned())),
            TikTokError::CreatorNotFound
        ));
        assert!(matches!(
            TikTokError::from_discovery(DiscoveryError::NoRoom("creator".to_owned())),
            TikTokError::CreatorOffline
        ));
    }
}
