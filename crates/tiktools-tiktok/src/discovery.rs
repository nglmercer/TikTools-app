//! Discovery values shared with the host plus upstream transport conversions.

pub use tiktools_tiktok_contract::discovery::{
    classify_refusal, is_challenge_refusal, is_rate_limit_refusal, is_session_refusal,
    DiscoveryFailure, DiscoveryFailureKind, LiveRoom,
};

pub(crate) fn failure_from_error(error: ttl_live_discovery::DiscoveryError) -> DiscoveryFailure {
    use ttl_live_discovery::DiscoveryError;
    let kind = match &error {
        DiscoveryError::Transport(_) => DiscoveryFailureKind::Transport,
        DiscoveryError::Status { status } => match status {
            401 | 403 => DiscoveryFailureKind::AuthRequired,
            429 => DiscoveryFailureKind::RateLimited,
            _ => DiscoveryFailureKind::Transport,
        },
        DiscoveryError::Decode(_) | DiscoveryError::TooLarge(_) => {
            DiscoveryFailureKind::InvalidResponse
        }
        DiscoveryError::EmptyResponse => DiscoveryFailureKind::AuthRequired,
        DiscoveryError::Refused(text) => classify_refusal(text),
        DiscoveryError::UserNotFound(_) | DiscoveryError::NoRoom(_) | DiscoveryError::Signer(_) => {
            DiscoveryFailureKind::Refused
        }
    };
    DiscoveryFailure {
        kind,
        message: error.to_string(),
    }
}

pub(crate) fn live_room_from_upstream(room: ttl_live_discovery::LiveRoom) -> LiveRoom {
    LiveRoom {
        unique_id: room.unique_id,
        room_id: room.room_id,
        nickname: room.nickname,
        title: room.title,
        viewers: room.viewers,
    }
}

#[cfg(test)]
mod tests {
    use super::{failure_from_error, DiscoveryFailureKind};
    use ttl_live_discovery::DiscoveryError;

    #[test]
    fn login_required_refusal_is_auth_required() {
        let error = DiscoveryError::Refused(
            "live search status_code=2483: Please login your account first".to_owned(),
        );
        let failure = failure_from_error(error);
        assert_eq!(failure.kind, DiscoveryFailureKind::AuthRequired);
    }

    #[test]
    fn rate_limit_refusal_is_rate_limited() {
        let error =
            DiscoveryError::Refused("live search status_code=1039: too many requests".to_owned());
        assert_eq!(
            failure_from_error(error).kind,
            DiscoveryFailureKind::RateLimited
        );
    }

    #[test]
    fn unparseable_refusal_stays_refused_not_retryable() {
        let error =
            DiscoveryError::Refused("live search status_code=10041: room has finished".to_owned());
        assert_eq!(
            failure_from_error(error).kind,
            DiscoveryFailureKind::Refused
        );
    }

    #[test]
    fn transport_and_decode_are_distinguished() {
        assert_eq!(
            failure_from_error(DiscoveryError::Transport("socket closed".to_owned())).kind,
            DiscoveryFailureKind::Transport
        );
        assert_eq!(
            failure_from_error(DiscoveryError::Decode("bad json".to_owned())).kind,
            DiscoveryFailureKind::InvalidResponse
        );
        assert_eq!(
            failure_from_error(DiscoveryError::EmptyResponse).kind,
            DiscoveryFailureKind::AuthRequired
        );
    }
}
