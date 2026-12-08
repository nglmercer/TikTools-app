#![forbid(unsafe_code)]

//! The application-owned automation contract layer.
//!
//! The native TikTok crate owns the wire-normalized live-event values. These
//! types describe the JSON envelope that TikTools sends to automation and the
//! frontend. The checked-in TypeScript contracts and event registry are
//! generated from this module; consumers should import those generated types
//! instead of recreating them.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

mod chat_command;
pub use chat_command::{
    apply_chat_command_fields, canonicalize_chat_event, parse_chat_command, ChatCommand,
    CHAT_COMMAND_PREFIXES,
};

pub mod tiktok;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AutomationUser {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    pub unique_id: String,
    pub nickname: String,
    pub sec_uid: String,
    /// Display-only avatar URL from the live event. Optional so older
    /// producers/consumers keep working; renderers must fall back to
    /// initials when it is absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    /// Message-scoped subscriber status reported by the live platform.
    /// Absent means unknown, not confirmed false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_subscriber: Option<bool>,
    /// Message-scoped moderator status reported by the live platform.
    /// Absent means unknown, not confirmed false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_moderator: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AutomationCreator {
    pub unique_id: String,
    pub room_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AutomationPoints {
    pub delta: f64,
    pub total: f64,
    pub level: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AutomationEvent {
    pub id: String,
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub event_type: String,
    pub timestamp: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator: Option<AutomationCreator>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<AutomationUser>,
    pub data: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<AutomationPoints>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_event_id: Option<String>,
    /// Provider-neutral evidence enrichment. Always optional: the base
    /// trigger contract works with no processor installed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intel: Option<EventIntel>,
}

/// Stable provider-neutral enrichment. The DTOs live in
/// `tiktools-plugin-api::intel` so processors build the same types the host
/// validates and the UI generates schema from; anything else a processor
/// emits stays under `intel.providers.<pluginId>`.
pub use tiktools_plugin_api::intel::{
    EventIntel, IntelComment, IntelComposition, IntelHandle, IntelLanguage, IntelLanguageCandidate,
    IntelNickname, IntelObfuscation, IntelProcessing, IntelPronunciation, IntelRebus, IntelSpam,
    IntelTts, IntelUnicode, IntelUser,
};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ChatAutomationData {
    pub comment: String,
    /// Structured artwork metadata for inline LIVE emotes. Missing on older
    /// events and omitted from JSON when the signer found none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emotes: Vec<ChatAutomationEmote>,
    /// Bot-style command token with no prefix, lowercased — `play` for
    /// `!play vaundy`. Present only when the comment is command-shaped; the
    /// host derives it authoritatively from `comment`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Everything after the command token, trimmed — `vaundy` for
    /// `!play vaundy`. Empty string for a bare command. Absent on plain chat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args: Option<String>,
    /// The single character that introduced the command (`!`, `/`, `-`, `.`),
    /// for rules that care which spelling their viewers use.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    pub method: String,
    pub msg_id: String,
    pub is_history: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmoteChatAutomationData {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emotes: Vec<ChatAutomationEmote>,
    pub method: String,
    pub msg_id: String,
    pub is_history: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ChatAutomationEmote {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emote_type: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_id: Option<String>,
}

/// Observed cumulative transition; a goal T crosses iff previous < T <= total.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CounterTransition {
    pub previous: u64,
    pub total: u64,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct LikeAggregation {
    pub global: Option<CounterTransition>,
    pub user: Option<CounterTransition>,
}
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct GiftAggregation {
    pub increment: u64,
    pub cumulative: u64,
    pub diamonds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct GiftAutomationData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aggregation: Option<GiftAggregation>,
    pub gift_id: String,
    pub gift_name: String,
    pub diamond_count: u64,
    pub repeat_count: u64,
    pub combo_count: u64,
    pub group_id: String,
    pub repeat_end: bool,
    pub streakable: bool,
    pub gift_icon_url: Option<String>,
    pub method: String,
    pub msg_id: String,
    pub is_history: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct LikeAutomationData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aggregation: Option<LikeAggregation>,
    pub count: u64,
    pub total: u64,
    pub method: String,
    pub msg_id: String,
    pub is_history: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SocialAutomationData {
    pub action: i64,
    pub follow_count: u64,
    pub share_count: u64,
    pub method: String,
    pub msg_id: String,
    pub is_history: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MemberAutomationData {
    pub member_count: u64,
    pub action: i32,
    pub method: String,
    pub msg_id: String,
    pub is_history: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomStatsAutomationData {
    pub viewers: u64,
    pub total_users: u64,
    pub popularity: u64,
    pub anonymous: u64,
    pub method: String,
    pub msg_id: String,
    pub is_history: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionAutomationData {
    pub unique_id: String,
    pub room_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PointsAwardedAutomationData {
    pub unique_id: String,
    pub delta: f64,
    pub total_points: f64,
    pub level: u32,
    pub currency_name: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PluginEmitAutomationData {
    pub emit_type: String,
    pub depth: u32,
    pub payload: Value,
}

/// Host-generated competition context. Optional winner and action fields are
/// populated only after the relevant durable state transition.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CompetitionAutomationData {
    pub competition_id: String,
    pub ranking_id: String,
    pub creator_id: String,
    pub room_id: String,
    pub generation: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub winner_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub winner_score: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection_mode: Option<tiktools_competitions::SelectionMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_status: Option<tiktools_competitions::ActionStatus>,
}

/// Root used by the schema generator so every public automation contract is
/// emitted into one deterministic `$defs` collection.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AutomationContracts {
    pub automation_user: AutomationUser,
    pub automation_creator: AutomationCreator,
    pub automation_points: AutomationPoints,
    pub automation_event: AutomationEvent,
    pub automation_intel: EventIntel,
    pub chat: ChatAutomationData,
    pub emote_chat: EmoteChatAutomationData,
    pub gift: GiftAutomationData,
    pub like: LikeAutomationData,
    pub social: SocialAutomationData,
    pub member: MemberAutomationData,
    pub room_stats: RoomStatsAutomationData,
    pub connection: ConnectionAutomationData,
    pub points_awarded: PointsAwardedAutomationData,
    pub plugin_emit: PluginEmitAutomationData,
    pub competition: CompetitionAutomationData,
}

/// Returns the complete schema as JSON for the repository generator.
pub fn automation_contract_schema() -> Value {
    let mut schema = serde_json::to_value(schemars::schema_for!(AutomationContracts))
        .expect("automation contract schema must serialize");
    tiktok::replace_tiktok_contract_schemas(&mut schema);
    schema
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_contracts_serialize_with_the_frontend_names() {
        let event = serde_json::to_value(AutomationEvent {
            id: "event-1".to_owned(),
            event_type: "tiktok.chat".to_owned(),
            timestamp: 1,
            connection_id: None,
            creator: None,
            user: Some(AutomationUser {
                user_id: Some("42".to_owned()),
                unique_id: "alice".to_owned(),
                nickname: "Alice".to_owned(),
                sec_uid: "".to_owned(),
                avatar_url: Some("https://cdn.example/a.png".to_owned()),
                is_subscriber: Some(true),
                is_moderator: Some(false),
            }),
            data: serde_json::json!({}),
            points: None,
            source_event_id: None,
            intel: None,
        })
        .expect("automation event should serialize");
        assert_eq!(event["type"], "tiktok.chat");
        assert_eq!(event["user"]["userId"], "42");
        assert_eq!(event["user"]["avatarUrl"], "https://cdn.example/a.png");
        assert_eq!(event["user"]["isSubscriber"], true);
        assert_eq!(event["user"]["isModerator"], false);
        assert!(event.get("intel").is_none());
    }

    #[test]
    fn generated_schema_has_the_same_envelope_keys() {
        let schema = automation_contract_schema();
        let properties = &schema["$defs"]["AutomationEvent"]["properties"];
        assert!(properties.get("type").is_some());
        assert!(properties.get("eventType").is_none());
        assert!(schema["$defs"]["AutomationUser"]["properties"]
            .get("avatarUrl")
            .is_some());
        assert!(!schema["$defs"]["AutomationUser"]["required"]
            .as_array()
            .is_some_and(|required| required.iter().any(|key| key == "avatarUrl")));
    }
}
