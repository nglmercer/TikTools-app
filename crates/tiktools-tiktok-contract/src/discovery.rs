//! Serializable discovery values shared by the host and connector process.

use serde::{Deserialize, Serialize};

/// A room returned by TikTok's browser-free live search endpoint.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LiveRoom {
    pub unique_id: String,
    pub room_id: String,
    pub nickname: String,
    pub title: String,
    pub viewers: u64,
}

/// Why a LIVE browse failed, at the granularity the control plane and the UI
/// need to react differently: sign in, slow down, retry, or give up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DiscoveryFailureKind {
    /// TikTok requires a signed-in session for this request.
    AuthRequired,
    /// TikTok asked the client to slow down.
    RateLimited,
    /// The request never completed (network failure or timeout).
    Transport,
    /// TikTok answered, but with a shape we do not understand.
    InvalidResponse,
    /// TikTok refused for another reason (region, finished room, ...).
    Refused,
}

/// A classified LIVE browse failure. The message is safe to surface: it is
/// derived from TikTok's own status text and never carries the cookie header.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[error("{message}")]
pub struct DiscoveryFailure {
    pub kind: DiscoveryFailureKind,
    pub message: String,
}

/// Split a webcast refusal into a login wall versus a rate limit. Extraction
/// is deliberately narrow: anything unrecognized stays `Refused` rather than
/// being guessed into a retryable bucket.
pub fn classify_refusal(text: &str) -> DiscoveryFailureKind {
    let lowered = text.to_ascii_lowercase();
    if (lowered.contains("rate limit") || lowered.contains("rate_limit"))
        || lowered.contains("too many")
        || (lowered.contains("too frequent") || lowered.contains("frequent requests"))
        || lowered.contains("slow down")
    {
        return DiscoveryFailureKind::RateLimited;
    }
    if is_session_refusal(text) || is_challenge_refusal(text) {
        return DiscoveryFailureKind::AuthRequired;
    }
    DiscoveryFailureKind::Refused
}

pub fn is_rate_limit_refusal(text: &str) -> bool {
    classify_refusal(text) == DiscoveryFailureKind::RateLimited
}

pub fn is_session_refusal(text: &str) -> bool {
    let lowered = text.to_ascii_lowercase();
    matches!(refusal_status_code(text), Some(2483 | 20003))
        || lowered.contains("please login your account first")
        || lowered.contains("user doesn't login")
}

pub fn is_challenge_refusal(text: &str) -> bool {
    let lowered = text.to_ascii_lowercase();
    lowered.contains("captcha")
        || lowered.contains("prove you are human")
        || lowered.contains("verification required")
}

/// Pull the numeric webcast status code out of a refusal message such as
/// `live search status_code=2483: Please login your account first`.
fn refusal_status_code(text: &str) -> Option<i64> {
    let after = text.split("status_code=").nth(1)?;
    let digits: String = after
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::{classify_refusal, refusal_status_code, DiscoveryFailureKind};

    #[test]
    fn status_codes_are_extracted_only_from_the_marker() {
        assert_eq!(refusal_status_code("status_code=2483: nope"), Some(2483));
        assert_eq!(refusal_status_code("no marker here"), None);
        assert_eq!(
            classify_refusal("status_code=2483: Please login"),
            DiscoveryFailureKind::AuthRequired
        );
        assert_eq!(
            classify_refusal("status_code=20003: session expired"),
            DiscoveryFailureKind::AuthRequired
        );
        assert_eq!(
            classify_refusal("status_code=10401: captcha challenge required"),
            DiscoveryFailureKind::AuthRequired
        );
    }
}
