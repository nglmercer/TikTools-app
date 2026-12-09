//! Per-type sample automation events for the `automation.test` harness.
//!
//! The live path builds automation envelopes by serializing the contract
//! structs in [`crate::contracts`]; samples do the same, so a test event can
//! never drift from the shape real events carry (same constructors, same
//! `camelCase` keys). Values mirror the frontend registry
//! (`scripts/generate-contracts.ts`): curated identities plus
//! discriminator-correct sentinels (share action 3, plain join action 0,
//! fresh emit depth 0).

use serde_json::{json, Value};

use crate::contracts::{
    AutomationUser, ChatAutomationData, ConnectionAutomationData, GiftAutomationData,
    LikeAutomationData, MemberAutomationData, PluginEmitAutomationData,
    PointsAwardedAutomationData, RoomStatsAutomationData, SocialAutomationData,
};
use crate::now_millis;

const SAMPLE_METHOD: &str = "WebcastSampleMessage";
const SAMPLE_MSG_ID: &str = "1";

fn sample_data<T: serde::Serialize>(data: T) -> Value {
    serde_json::to_value(data).expect("sample automation data must serialize")
}

/// Curated demo identity shared by every user-carrying sample (and by
/// plugin manifest samples, which have no user of their own).
pub(crate) fn sample_user() -> Value {
    sample_data(AutomationUser {
        user_id: Some("1".to_owned()),
        unique_id: "usuario_demo".to_owned(),
        nickname: "Viewer Demo".to_owned(),
        sec_uid: String::new(),
        avatar_url: Some("sample".to_owned()),
        is_subscriber: None,
        is_moderator: None,
    })
}

/// `(data, user)` for one trigger. Envelope-only events (room stats,
/// connection, points, internal emits) carry no user, matching the live path.
fn sample_data_for(event_type: &str) -> (Value, Option<Value>) {
    let user = || Some(sample_user());
    let method = || SAMPLE_METHOD.to_owned();
    let msg_id = || SAMPLE_MSG_ID.to_owned();
    match event_type {
        "tiktok.chat" => (
            sample_data(ChatAutomationData {
                comment: "Hello there".to_owned(),
                emotes: Vec::new(),
                command: None,
                args: None,
                prefix: None,
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            user(),
        ),
        "tiktok.emote_chat" => (
            sample_data(crate::contracts::EmoteChatAutomationData {
                emotes: vec![crate::contracts::ChatAutomationEmote {
                    id: "sample-emote".to_owned(),
                    shortcode: None,
                    image_url: Some("https://example.com/emote.webp".to_owned()),
                    index: None,
                    emote_type: None,
                    package_id: None,
                }],
                method: "WebcastEmoteChatMessage".to_owned(),
                msg_id: msg_id(),
                is_history: false,
            }),
            user(),
        ),
        "tiktok.gift" => (
            sample_data(GiftAutomationData {
                aggregation: None,
                gift_id: "5655".to_owned(),
                gift_name: "Rose".to_owned(),
                diamond_count: 1,
                repeat_count: 1,
                combo_count: 1,
                group_id: "sample".to_owned(),
                repeat_end: false,
                streakable: false,
                gift_icon_url: Some("sample".to_owned()),
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            user(),
        ),
        "tiktok.like" => (
            sample_data(LikeAutomationData {
                aggregation: None,
                count: 1,
                total: 1,
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            user(),
        ),
        "tiktok.follow" => (
            sample_data(SocialAutomationData {
                action: 1,
                follow_count: 1,
                share_count: 1,
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            user(),
        ),
        "tiktok.share" => (
            sample_data(SocialAutomationData {
                action: 3,
                follow_count: 1,
                share_count: 1,
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            user(),
        ),
        "tiktok.repost" => (
            sample_data(SocialAutomationData {
                action: 4,
                follow_count: 1,
                share_count: 1,
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            user(),
        ),
        "tiktok.social" => (
            sample_data(SocialAutomationData {
                action: 0,
                follow_count: 1,
                share_count: 1,
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            user(),
        ),
        "tiktok.join" => (
            sample_data(MemberAutomationData {
                member_count: 1,
                action: 0,
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            user(),
        ),
        "tiktok.room_stats" => (
            sample_data(RoomStatsAutomationData {
                viewers: 1,
                total_users: 1,
                popularity: 1,
                anonymous: 1,
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            None,
        ),
        "tiktok.subscribe" => (
            sample_data(crate::contracts::SubscribeAutomationData {
                sub_month: 1,
                subscribe_type: 0,
                old_subscribe_status: 0,
                subscribing_status: 1,
                exhibition_type: 0,
                message_type: 0,
                gift_source: 0,
                message_display_style: 0,
                is_send: true,
                is_custom: false,
                package_id: String::new(),
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            user(),
        ),
        "tiktok.envelope" => (
            sample_data(crate::contracts::EnvelopeAutomationData {
                envelope_id: "sample".to_owned(),
                envelope_idc: "sample".to_owned(),
                business_type: 0,
                display: 0,
                diamond_count: 1,
                people_count: 1,
                unpack_at: 0,
                send_user_name: "Viewer Demo".to_owned(),
                send_user_id: "1".to_owned(),
                send_user_avatar_url: Some("sample".to_owned()),
                create_at: String::new(),
                room_id: "sample".to_owned(),
                follow_show_status: 0,
                skin_id: 0,
                vote_count: 0,
                super_fan_count: 0,
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            None,
        ),
        "tiktok.control" => (
            sample_data(crate::contracts::ControlAutomationData {
                action: 1,
                kind: "stream_paused".to_owned(),
                tips: "Sample".to_owned(),
                float_text: String::new(),
                float_style: 0,
                perception_audience_text: String::new(),
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            None,
        ),
        "tiktok.question" => (
            sample_data(crate::contracts::QuestionAutomationData {
                question_id: 1,
                content: "Hello there".to_owned(),
                answer_status: 0,
                create_time: 1,
                create_from: 0,
                answer_from: 0,
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            user(),
        ),
        "tiktok.room_pin" => (
            sample_data(crate::contracts::RoomPinAutomationData {
                action: 1,
                pinned_method: "WebcastChatMessage".to_owned(),
                pin_time: 1,
                display_duration: 1,
                pin_msg_id: 1,
                ec_streamer_key: String::new(),
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            user(),
        ),
        "tiktok.room_notice" => (
            sample_data(crate::contracts::RoomAutomationData {
                content: "Hello there".to_owned(),
                source: 0,
                scene: String::new(),
                sub_scene: String::new(),
                is_welcome: false,
                support_landscape: false,
                show_duration_ms: 0,
                schema: String::new(),
                signature: String::new(),
                signature_version: String::new(),
                icon_url: None,
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            None,
        ),
        "tiktok.banner" => (
            sample_data(crate::contracts::BannerAutomationData {
                display_text: "Hello there".to_owned(),
                describe: String::new(),
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            None,
        ),
        "tiktok.goal_update" => (
            sample_data(crate::contracts::GoalUpdateAutomationData {
                contributor_id: 1,
                contributor_id_str: "1".to_owned(),
                contributor_display_id: "usuario_demo".to_owned(),
                contributor_avatar_url: Some("sample".to_owned()),
                contribute_count: 1,
                contribute_score: 1,
                gift_repeat_count: 1,
                update_source: 2,
                goal_extra: String::new(),
                goal_id: 1,
                goal_id_str: "1".to_owned(),
                goal_type: 0,
                goal_status: 0,
                goal_description: String::new(),
                indicator_key: String::new(),
                indicator_op: 0,
                contribute_subgoal: Some(crate::contracts::GoalSubGoalAutomationData {
                    subgoal_type: 0,
                    id: 1,
                    id_str: "1".to_owned(),
                    progress: 1,
                    target: 1,
                    gift_name: "Rose".to_owned(),
                    gift_diamond_count: 1,
                    recommended_text: String::new(),
                    recommended_header: String::new(),
                }),
                sub_goals: Vec::new(),
                pin_info: None,
                stats_total_coins: 1,
                stats_total_contributor: 1,
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            None,
        ),
        "tiktok.link_mic" => (
            sample_data(crate::contracts::LinkMicAutomationData {
                message_type: 0,
                anchor_linkmic_id: 1,
                anchor_linkmic_id_str: "1".to_owned(),
                user_id: 1,
                fan_ticket: 1,
                total_linkmic_fan_ticket: 1,
                channel_id: 1,
                layout: 0,
                vendor: 0,
                dimension: 0,
                theme: String::new(),
                invite_uid: 0,
                answer: 0,
                start_time: 1,
                start_time_ms: 1,
                duration: 0,
                match_type: 0,
                win: false,
                show_popup: false,
                prompts: String::new(),
                to_user_id: 0,
                linkmic_layout: 0,
                from_user_id: 0,
                tips: String::new(),
                confluence_type: 0,
                from_room_id: 0,
                invite_type: 0,
                sub_type: 0,
                rival_anchor_id: 0,
                rival_linkmic_id: 0,
                rival_linkmic_id_str: String::new(),
                sec_invite_uid: 0,
                scene: 0,
                sec_apply_uid: 0,
                sec_from_user_id: String::new(),
                sec_to_user_id: String::new(),
                reply_type: 0,
                reply_prompts: String::new(),
                fan_ticket_icon_type: 0,
                linked_users: Vec::new(),
                method: method(),
                msg_id: msg_id(),
                is_history: false,
            }),
            None,
        ),
        "tiktok.connected" | "tiktok.disconnected" => (
            sample_data(ConnectionAutomationData {
                unique_id: "sample".to_owned(),
                room_id: "sample".to_owned(),
            }),
            None,
        ),
        "points.awarded" => (
            sample_data(PointsAwardedAutomationData {
                unique_id: "sample".to_owned(),
                delta: 1.0,
                total_points: 1.0,
                level: 1,
                currency_name: "sample".to_owned(),
                reason: "sample".to_owned(),
            }),
            None,
        ),
        "plugin.emit" => (
            sample_data(PluginEmitAutomationData {
                emit_type: "plugin.sample".to_owned(),
                depth: 0,
                payload: json!({}),
            }),
            None,
        ),
        // Unknown (usually undeclared plugin) triggers: an honest empty
        // payload. Declared plugin types never reach here — the dispatch
        // layer prefers the manifest sample first.
        _ => (json!({}), user()),
    }
}

/// Fresh sample envelope for a trigger (timestamp set, safe to mutate).
pub(crate) fn sample_automation_event(event_type: &str) -> Value {
    let (data, user) = sample_data_for(event_type);
    let mut event = json!({
        "id": "sample-event",
        "type": event_type,
        "timestamp": now_millis(),
        "data": data,
    });
    if let Some(user) = user {
        event["user"] = user;
    }
    event
}

/// Pins a synthetic event to filters whose configured value can be written
/// straight into the sample and satisfy the predicate: `eq`, `starts-with`,
/// `contains`, `in`, `is-true` and `is-false`. That way firing or testing a
/// `comment ^= !play` rule exercises its own configuration (the sample
/// comment becomes `!play`) instead of failing against "Hello there".
///
/// Ranges and `neq` are deliberately never pinned: a boundary or inequality
/// has no value that is both honest and guaranteed to pass, so those filters
/// still evaluate against the real sample and can genuinely fail. Values
/// coerce to the pinned field's JSON type (numbers stay numbers). Returns
/// display-ready `path='value'` entries for honest reporting.
///
/// Callers must only pin synthetic (sample) envelopes: live and custom
/// data stay truthful even when they match nothing.
pub(crate) fn pin_event_to_record(event: &mut Value, record: &Value) -> Vec<String> {
    // `anyOf` needs only one winning group: pin the first group's filters
    // first so the mandatory `filters` write last and win path conflicts.
    let mut specs: Vec<&Value> = Vec::new();
    if let Some(group) = record
        .get("anyOf")
        .and_then(Value::as_array)
        .and_then(|groups| groups.first())
        .and_then(Value::as_array)
    {
        specs.extend(group.iter());
    }
    if let Some(filters) = record.get("filters").and_then(Value::as_array) {
        specs.extend(filters.iter());
    }
    let mut pinned = Vec::new();
    for filter in specs {
        let operator = filter
            .get("operator")
            .and_then(Value::as_str)
            .unwrap_or("eq");
        let Some(path) = filter.get("path").and_then(Value::as_str) else {
            continue;
        };
        let (value, label) = match operator {
            "eq" | "starts-with" | "contains" => {
                // `values` wins over `value` in the matcher, so the pin uses
                // the first declared candidate — the same branch `any`
                // would pick first.
                let candidate = filter
                    .get("values")
                    .and_then(Value::as_array)
                    .and_then(|values| values.first())
                    .and_then(Value::as_str)
                    .or_else(|| filter.get("value").and_then(Value::as_str));
                let Some(value) = candidate else {
                    continue;
                };
                (Value::String(value.to_owned()), value.to_owned())
            }
            "in" => {
                let Some(value) = filter
                    .get("values")
                    .and_then(Value::as_array)
                    .and_then(|values| values.first())
                    .and_then(Value::as_str)
                else {
                    continue;
                };
                (Value::String(value.to_owned()), value.to_owned())
            }
            "is-true" => (Value::Bool(true), "true".to_owned()),
            "is-false" => (Value::Bool(false), "false".to_owned()),
            // Ranges and inequality stay truthful: a pinned boundary would
            // hide a genuinely failing comparison.
            _ => continue,
        };
        if pin_event_value(event, path, value) {
            pinned.push(format!("{path}='{label}'"));
        }
    }
    pinned
}

fn pin_event_value(event: &mut Value, path: &str, value: Value) -> bool {
    let mut parts: Vec<&str> = path
        .trim()
        .trim_start_matches("{{")
        .trim_end_matches("}}")
        .trim()
        .trim_matches('.')
        .split('.')
        .filter(|part| !part.is_empty())
        .collect();
    if parts.first() == Some(&"event") {
        parts.remove(0);
    }
    let Some((leaf, parents)) = parts.split_last() else {
        return false;
    };
    let mut current = event;
    for part in parents {
        if !current.is_object() {
            return false;
        }
        if current.get(part).is_none() {
            current[part] = Value::Object(Default::default());
        }
        current = &mut current[part];
    }
    if !current.is_object() {
        return false;
    }
    let existing = current.get(*leaf);
    current[*leaf] = match value {
        Value::Bool(flag) => Value::Bool(flag),
        Value::String(text) => coerce_pin_value(existing, &text),
        other => other,
    };
    true
}

fn coerce_pin_value(existing: Option<&Value>, value: &str) -> Value {
    match existing {
        Some(Value::Number(_)) => {
            value
                .trim()
                .parse::<i64>()
                .map(Value::from)
                .unwrap_or_else(|_| {
                    value
                        .trim()
                        .parse::<f64>()
                        .ok()
                        .filter(|number| number.is_finite())
                        .and_then(serde_json::Number::from_f64)
                        .map(Value::Number)
                        .unwrap_or_else(|| Value::String(value.to_owned()))
                })
        }
        Some(Value::Bool(_)) => match value.trim().to_ascii_lowercase().as_str() {
            "true" | "1" => Value::Bool(true),
            "false" | "0" => Value::Bool(false),
            _ => Value::String(value.to_owned()),
        },
        _ => Value::String(value.to_owned()),
    }
}

/// Keeps a chat event's comment coherent with a pinned `command`: the
/// enrichment pipeline re-derives command fields from the comment, so a pin
/// that only writes `data.command` would be stripped again against the
/// sample's non-command comment. Rewriting the comment to the command shape
/// makes the sample survive the authoritative parse unchanged. No-op when
/// nothing command-shaped was pinned or the comment already agrees.
pub(crate) fn cohere_chat_command_pin(event: &mut Value) {
    if event.get("type").and_then(Value::as_str) != Some("tiktok.chat") {
        return;
    }
    let Some(data) = event.get_mut("data").and_then(Value::as_object_mut) else {
        return;
    };
    let Some(command) = data
        .get("command")
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        return;
    };
    let comment = data
        .get("comment")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    if crate::contracts::parse_chat_command(&comment)
        .is_some_and(|parsed| parsed.command == command)
    {
        return;
    }
    let args = data
        .get("args")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let prefix = data
        .get("prefix")
        .and_then(Value::as_str)
        .and_then(|pinned| pinned.chars().next())
        .filter(|pinned| crate::contracts::CHAT_COMMAND_PREFIXES.contains(pinned))
        .unwrap_or('!');
    let rewritten = if args.is_empty() {
        format!("{prefix}{command}")
    } else {
        format!("{prefix}{command} {args}")
    };
    data.insert("comment".to_owned(), Value::String(rewritten));
    crate::contracts::apply_chat_command_fields(data);
}

/// Keeps a gift event's name/id pair coherent with the gift catalog after
/// pinning: when the record pins `giftName`, the id follows the catalog
/// entry (and vice versa). Explicitly pinned sides always win — only the
/// unpinned side is ever adjusted, and unknown names leave the sample id
/// untouched instead of inventing one.
pub(crate) fn cohere_gift_pair(event: &mut Value, pinned: &[String], catalog: &[Value]) -> bool {
    if event.get("type").and_then(Value::as_str) != Some("tiktok.gift") {
        return false;
    }
    let Some(data) = event.get_mut("data").and_then(Value::as_object_mut) else {
        return false;
    };
    if catalog.is_empty() {
        return false;
    }
    let targets = |field: &str| {
        pinned.iter().any(|pin| {
            pin.starts_with(&format!("event.data.{field}="))
                || pin.starts_with(&format!("data.{field}="))
        })
    };
    let name_pinned = targets("giftName");
    let id_pinned = targets("giftId");
    // Only fill the missing side of a pinned pair: without pins the sample
    // stays exactly as curated, and double pins stay exactly as configured.
    if !name_pinned && !id_pinned {
        return false;
    }
    let name = data
        .get("giftName")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty());
    let id = data
        .get("giftId")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty());
    if name_pinned && !id_pinned {
        if let Some(name) = name {
            if let Some(entry) = catalog_entry_by_name(catalog, name) {
                if let Some(entry_id) = entry.get("id").and_then(Value::as_str) {
                    data.insert("giftId".to_owned(), Value::String(entry_id.to_owned()));
                    return true;
                }
            }
        }
    } else if id_pinned && !name_pinned {
        if let Some(id) = id {
            if let Some(entry) = catalog
                .iter()
                .find(|entry| entry.get("id").and_then(Value::as_str) == Some(id))
            {
                if let Some(entry_name) = entry.get("name").and_then(Value::as_str) {
                    data.insert("giftName".to_owned(), Value::String(entry_name.to_owned()));
                    return true;
                }
            }
        }
    }
    false
}

fn catalog_entry_by_name<'a>(catalog: &'a [Value], name: &str) -> Option<&'a Value> {
    catalog
        .iter()
        .find(|entry| entry.get("name").and_then(Value::as_str) == Some(name))
        .or_else(|| {
            catalog.iter().find(|entry| {
                entry
                    .get("name")
                    .and_then(Value::as_str)
                    .is_some_and(|candidate| candidate.eq_ignore_ascii_case(name))
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every built-in trigger samples the contract the frontend registry
    /// documents for it — no shared generic blob.
    #[test]
    fn samples_cover_every_builtin_trigger_with_its_own_shape() {
        let cases: &[(&str, &[&str], bool)] = &[
            (
                "tiktok.chat",
                &["comment", "method", "msgId", "isHistory"],
                true,
            ),
            (
                "tiktok.gift",
                &[
                    "giftId",
                    "giftName",
                    "diamondCount",
                    "repeatCount",
                    "comboCount",
                    "groupId",
                    "repeatEnd",
                    "streakable",
                    "method",
                    "msgId",
                    "isHistory",
                ],
                true,
            ),
            (
                "tiktok.like",
                &["count", "total", "method", "msgId", "isHistory"],
                true,
            ),
            (
                "tiktok.follow",
                &[
                    "action",
                    "followCount",
                    "shareCount",
                    "method",
                    "msgId",
                    "isHistory",
                ],
                true,
            ),
            (
                "tiktok.share",
                &[
                    "action",
                    "followCount",
                    "shareCount",
                    "method",
                    "msgId",
                    "isHistory",
                ],
                true,
            ),
            (
                "tiktok.repost",
                &[
                    "action",
                    "followCount",
                    "shareCount",
                    "method",
                    "msgId",
                    "isHistory",
                ],
                true,
            ),
            (
                "tiktok.social",
                &[
                    "action",
                    "followCount",
                    "shareCount",
                    "method",
                    "msgId",
                    "isHistory",
                ],
                true,
            ),
            (
                "tiktok.join",
                &["memberCount", "action", "method", "msgId", "isHistory"],
                true,
            ),
            (
                "tiktok.room_stats",
                &[
                    "viewers",
                    "totalUsers",
                    "popularity",
                    "anonymous",
                    "method",
                    "msgId",
                    "isHistory",
                ],
                false,
            ),
            ("tiktok.connected", &["uniqueId", "roomId"], false),
            ("tiktok.disconnected", &["uniqueId", "roomId"], false),
            (
                "points.awarded",
                &[
                    "uniqueId",
                    "delta",
                    "totalPoints",
                    "level",
                    "currencyName",
                    "reason",
                ],
                false,
            ),
            ("plugin.emit", &["emitType", "depth", "payload"], false),
        ];
        for (trigger, keys, has_user) in cases {
            let event = sample_automation_event(trigger);
            assert_eq!(event["type"], *trigger, "type for {trigger}");
            assert_eq!(event["id"], "sample-event", "id for {trigger}");
            let data = event["data"].as_object().expect("data must be an object");
            for key in *keys {
                assert!(data.contains_key(*key), "{trigger} sample lacks `{key}`");
            }
            assert_eq!(
                event.get("user").is_some(),
                *has_user,
                "{trigger} user presence"
            );
        }
    }

    #[test]
    fn gift_sample_keeps_the_values_condition_tests_rely_on() {
        let event = sample_automation_event("tiktok.gift");
        assert_eq!(event["data"]["giftName"], "Rose");
        assert_eq!(event["data"]["giftId"], "5655");
        assert!(event["data"]["diamondCount"].as_u64().unwrap_or_default() >= 1);
    }

    #[test]
    fn action_discriminators_match_the_live_mapping() {
        assert_eq!(
            sample_automation_event("tiktok.follow")["data"]["action"],
            1
        );
        assert_eq!(sample_automation_event("tiktok.share")["data"]["action"], 3);
        assert_eq!(
            sample_automation_event("tiktok.repost")["data"]["action"],
            4
        );
        assert_eq!(
            sample_automation_event("tiktok.social")["data"]["action"],
            0
        );
        assert_eq!(sample_automation_event("tiktok.join")["data"]["action"], 0);
        assert_eq!(sample_automation_event("plugin.emit")["data"]["depth"], 0);
    }

    #[test]
    fn pinning_applies_eq_filters_with_type_coercion() {
        let mut event = sample_automation_event("tiktok.gift");
        let record = serde_json::json!({
            "trigger": "tiktok.gift",
            "filters": [
                {"path": "event.data.giftName", "operator": "eq", "value": "Galaxy"},
                {"path": "event.data.comboCount", "operator": "eq", "value": "7"},
                {"path": "event.data.repeatEnd", "operator": "eq", "value": "true"},
                {"path": "event.user.uniqueId", "operator": "eq", "value": "luna_dev"},
                {"path": "event.data.diamondCount", "operator": "gte", "value": "100"},
                {"path": "event.data.giftId", "operator": "neq", "value": "56"},
            ]
        });
        let pinned = pin_event_to_record(&mut event, &record);
        assert_eq!(
            pinned,
            vec![
                "event.data.giftName='Galaxy'",
                "event.data.comboCount='7'",
                "event.data.repeatEnd='true'",
                "event.user.uniqueId='luna_dev'",
            ]
        );
        assert_eq!(event["data"]["giftName"], "Galaxy");
        assert_eq!(event["data"]["comboCount"], 7);
        assert_eq!(event["data"]["repeatEnd"], true);
        assert_eq!(event["user"]["uniqueId"], "luna_dev");
        // Ranges and inequality never pin: they stay truthful and can fail.
        assert_eq!(event["data"]["diamondCount"], 1);
        assert_eq!(event["data"]["giftId"], "5655");
    }

    #[test]
    fn pinning_applies_string_membership_and_boolean_operators() {
        let mut event = sample_automation_event("tiktok.chat");
        let record = serde_json::json!({
            "trigger": "tiktok.chat",
            "filters": [
                {"path": "event.data.comment", "operator": "starts-with", "value": "!play"},
                {"path": "event.user.nickname", "operator": "contains", "value": "Demo"},
                {"path": "event.type", "operator": "in", "values": ["tiktok.chat"]},
                {"path": "event.data.isHistory", "operator": "is-false", "value": ""},
                {"path": "event.user.userId", "operator": "is-true", "value": ""},
            ]
        });
        let pinned = pin_event_to_record(&mut event, &record);
        assert_eq!(
            pinned,
            vec![
                "event.data.comment='!play'",
                "event.user.nickname='Demo'",
                "event.type='tiktok.chat'",
                "event.data.isHistory='false'",
                "event.user.userId='true'",
            ]
        );
        assert_eq!(event["data"]["comment"], "!play");
        assert_eq!(event["user"]["nickname"], "Demo");
        assert_eq!(event["type"], "tiktok.chat");
        assert_eq!(event["data"]["isHistory"], false);
        assert_eq!(event["user"]["userId"], true);
        // The pinned values are exactly the filter operands, so the matcher
        // (exercised by the shared filter corpus) passes every row above.
    }

    #[test]
    fn pinning_ignores_malformed_and_mistyped_filters() {
        let mut event = sample_automation_event("tiktok.chat");
        let record = serde_json::json!({
            "trigger": "tiktok.chat",
            "filters": [
                {"operator": "eq", "value": "x"},
                {"path": "event.data.comment", "operator": "eq"},
                {"path": "", "operator": "eq", "value": "x"},
                {"path": "event.data.comment.text", "operator": "eq", "value": "x"},
            ]
        });
        assert!(pin_event_to_record(&mut event, &record).is_empty());
        assert_eq!(event["data"]["comment"], "Hello there");
    }

    fn catalog() -> Vec<Value> {
        vec![
            serde_json::json!({"id": "5655", "name": "Rose", "diamondCount": 1}),
            serde_json::json!({"id": "9999", "name": "Galaxy", "diamondCount": 1000}),
        ]
    }

    #[test]
    fn coherence_follows_the_pinned_side_from_the_catalog() {
        // Pinned name pulls the catalog id.
        let mut event = sample_automation_event("tiktok.gift");
        let pinned = vec!["event.data.giftName='Galaxy'".to_owned()];
        event["data"]["giftName"] = Value::String("Galaxy".to_owned());
        assert!(cohere_gift_pair(&mut event, &pinned, &catalog()));
        assert_eq!(event["data"]["giftId"], "9999");

        // Pinned id pulls the catalog name, replacing the sample name.
        let mut event = sample_automation_event("tiktok.gift");
        let pinned = vec!["event.data.giftId='9999'".to_owned()];
        event["data"]["giftId"] = Value::String("9999".to_owned());
        assert!(cohere_gift_pair(&mut event, &pinned, &catalog()));
        assert_eq!(event["data"]["giftName"], "Galaxy");
    }

    #[test]
    fn coherence_leaves_explicit_and_unknown_pairs_alone() {
        // Double pins win over the catalog.
        let mut event = sample_automation_event("tiktok.gift");
        let pinned = vec![
            "event.data.giftName='Custom'".to_owned(),
            "event.data.giftId='1'".to_owned(),
        ];
        event["data"]["giftName"] = Value::String("Custom".to_owned());
        event["data"]["giftId"] = Value::String("1".to_owned());
        assert!(!cohere_gift_pair(&mut event, &pinned, &catalog()));
        assert_eq!(event["data"]["giftName"], "Custom");
        assert_eq!(event["data"]["giftId"], "1");

        // Unknown names keep the sample id instead of inventing one.
        let mut event = sample_automation_event("tiktok.gift");
        let pinned = vec!["event.data.giftName='Nope'".to_owned()];
        event["data"]["giftName"] = Value::String("Nope".to_owned());
        assert!(!cohere_gift_pair(&mut event, &pinned, &catalog()));
        assert_eq!(event["data"]["giftId"], "5655");

        // No pins, no rewrite — even if the catalog disagrees.
        let mut event = sample_automation_event("tiktok.gift");
        assert!(!cohere_gift_pair(&mut event, &[], &catalog()));
        assert_eq!(event["data"]["giftId"], "5655");

        // Non-gift events are untouched.
        let mut event = sample_automation_event("tiktok.chat");
        assert!(!cohere_gift_pair(
            &mut event,
            &["event.data.comment='x'".to_owned()],
            &catalog()
        ));
    }
}
