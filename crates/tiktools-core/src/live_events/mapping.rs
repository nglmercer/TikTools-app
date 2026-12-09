use crate::AppCore;
#[cfg(feature = "native-tiktok")]
use crate::NativeLiveEvent;
use crate::helpers::{LiveContext, now_millis};
#[cfg(feature = "native-tiktok")]
use crate::helpers::{clean_unique_id, native_user, user_value};
#[cfg(all(test, feature = "native-tiktok"))]
use crate::recover_rwlock_read;
#[cfg(feature = "native-tiktok")]
use crate::services::{AwardOptions, PointAction};
use serde_json::json;

#[cfg(feature = "native-tiktok")]
fn automation_user(user: &tiktools_tiktok::events::EventUser) -> crate::contracts::AutomationUser {
    crate::contracts::AutomationUser {
        user_id: (user.id != 0).then(|| user.id.to_string()),
        unique_id: clean_unique_id(&user.unique_id).unwrap_or_else(|| "viewer".to_owned()),
        nickname: user.nickname.clone(),
        sec_uid: user.sec_uid.clone(),
        avatar_url: user.avatar_url.clone(),
        is_subscriber: user.is_subscriber,
        is_moderator: user.is_moderator,
    }
}

#[cfg(feature = "native-tiktok")]
fn goal_subgoal_automation(
    subgoal: &tiktools_tiktok::events::GoalSubGoal,
) -> crate::contracts::GoalSubGoalAutomationData {
    crate::contracts::GoalSubGoalAutomationData {
        subgoal_type: subgoal.subgoal_type,
        id: subgoal.id,
        id_str: subgoal.id_str.clone(),
        progress: subgoal.progress,
        target: subgoal.target,
        gift_name: subgoal.gift_name.clone(),
        gift_diamond_count: subgoal.gift_diamond_count,
        recommended_text: subgoal.recommended_text.clone(),
        recommended_header: subgoal.recommended_header.clone(),
    }
}

#[cfg(feature = "native-tiktok")]
fn goal_pin_automation(
    pin_info: &tiktools_tiktok::events::GoalPinInfo,
) -> crate::contracts::GoalPinInfoAutomationData {
    crate::contracts::GoalPinInfoAutomationData {
        pin: pin_info.pin,
        unpin: pin_info.unpin,
        pin_end_time: pin_info.pin_end_time,
        sub_goal_id: pin_info.sub_goal_id,
        sub_goal_id_str: pin_info.sub_goal_id_str.clone(),
    }
}

/// Stable wire name of a classified control kind, matching the canonical
/// `ControlKind` serde names.
#[cfg(feature = "native-tiktok")]
fn control_kind_name(kind: tiktools_tiktok::events::ControlKind) -> &'static str {
    use tiktools_tiktok::events::ControlKind;
    match kind {
        ControlKind::StreamPaused => "stream_paused",
        ControlKind::StreamUnpaused => "stream_unpaused",
        ControlKind::StreamEnded => "stream_ended",
        ControlKind::StreamSuspended => "stream_suspended",
        ControlKind::Other => "other",
        ControlKind::Unknown => "unknown",
    }
}

#[cfg(feature = "native-tiktok")]
fn automation_emotes(
    emotes: &[tiktools_tiktok::events::LiveEmote],
) -> Vec<crate::contracts::ChatAutomationEmote> {
    emotes
        .iter()
        .map(|emote| crate::contracts::ChatAutomationEmote {
            id: emote.id.clone(),
            shortcode: emote.shortcode.clone(),
            image_url: emote.image_url.clone(),
            index: emote.index,
            emote_type: emote.emote_type,
            package_id: emote.package_id.clone(),
        })
        .collect()
}

impl AppCore {
    #[cfg(feature = "native-tiktok")]
    pub(crate) fn ui_event_and_points(
        &self,
        event: &NativeLiveEvent,
        context: Option<&LiveContext>,
    ) -> Option<(serde_json::Value, PointAction, AwardOptions, &'static str)> {
        // User-less kinds (envelope, control, room notice, banner, goal
        // update, link mic) supply their own display author in their arm;
        // the default user keeps their empty fields out of the shared
        // avatar/role stamps below.
        let fallback_user = tiktools_tiktok::events::EventUser::default();
        let user = native_user(event).unwrap_or(&fallback_user);
        let unique_id = clean_unique_id(&user.unique_id).unwrap_or_else(|| "viewer".to_owned());
        let base_options = || AwardOptions {
            user_id: (user.id != 0).then(|| user.id.to_string()),
            nickname: (!user.nickname.is_empty()).then(|| user.nickname.clone()),
            avatar_url: user.avatar_url.clone(),
            is_subscriber: user.is_subscriber,
            ..AwardOptions::default()
        };
        let (mut ui_event, action, options, reason) = match &event.base {
            tiktools_tiktok::events::CanonicalLiveEvent::Chat(chat) => Some((
                json!({
                    "kind": "chat",
                    "author": unique_id,
                    "nickname": user.nickname,
                    "text": chat.comment,
                    "emotes": serde_json::to_value(&chat.emotes)
                        .expect("chat emotes must serialize"),
                    "i18nKey": "chatMessage",
                    "i18nParams": {"comment": chat.comment}
                }),
                PointAction::Chat,
                base_options(),
                "chat",
            )),
            tiktools_tiktok::events::CanonicalLiveEvent::EmoteChat(chat) => Some((
                json!({
                    "kind": "chat",
                    "author": unique_id,
                    "nickname": user.nickname,
                    "text": "",
                    "emotes": serde_json::to_value(&chat.emotes)
                        .expect("emote chat metadata must serialize"),
                    "i18nKey": "chatMessage",
                    "i18nParams": {"comment": ""}
                }),
                // Emote-only messages are visible chat activity but do not
                // qualify for comment points.
                PointAction::Manual,
                base_options(),
                "emote_chat",
            )),
            tiktools_tiktok::events::CanonicalLiveEvent::Gift(gift) => {
                let gift_name = event.gift_name().unwrap_or("Gift");
                let diamond_count = event.gift_diamond_count().unwrap_or(gift.diamond_count);
                let count = gift.repeat_count.max(gift.combo_count).max(1);
                let diamonds = diamond_count;
                let total_diamonds = diamonds.saturating_mul(count);
                let mut options = base_options();
                if !event.gift_streakable() || gift.repeat_end {
                    options.diamond_count = Some(total_diamonds as f64);
                }
                let event = json!({
                    "kind": "gift",
                    "author": unique_id,
                    "nickname": user.nickname,
                    "text": format!("sent {count}× {gift_name} ({total_diamonds})"),
                    "giftDetails": {
                        "giftId": gift.gift_id.to_string(),
                        "name": gift_name,
                        "count": count,
                        "diamonds": total_diamonds,
                        "imageUrl": event.gift_icon_url(),
                        "groupId": gift.group_id.to_string(),
                        "repeatEnd": gift.repeat_end,
                        "streakable": event.gift_streakable()
                    },
                    "i18nKey": "giftSent",
                    "i18nParams": {"count": count, "giftName": gift_name, "diamonds": total_diamonds}
                });
                Some((event, PointAction::Gift, options, "gift"))
            }
            tiktools_tiktok::events::CanonicalLiveEvent::Like(like) => {
                let count = like.count;
                let mut options = base_options();
                options.count = Some(count as f64);
                Some((
                    json!({
                        "kind": "like",
                        "author": unique_id,
                        "nickname": user.nickname,
                        "text": format!("sent {} {}", count, if count == 1 { "like" } else { "likes" }),
                        "likeCount": count,
                        "i18nKey": "likeSent",
                        "i18nParams": {"count": count}
                    }),
                    PointAction::Like,
                    options,
                    "like",
                ))
            }
            tiktools_tiktok::events::CanonicalLiveEvent::Member(_) => Some((
                json!({
                    "kind": "member",
                    "author": unique_id,
                    "nickname": user.nickname,
                    "text": "joined the LIVE",
                    "i18nKey": "joinedLive",
                    "i18nParams": {}
                }),
                PointAction::Join,
                base_options(),
                "join",
            )),
            tiktools_tiktok::events::CanonicalLiveEvent::Social(social) => {
                use tiktools_tiktok::events::SocialKind;
                let (text, i18n_key, point_action, reason) =
                    match tiktools_tiktok::events::classify_social_action(social.action) {
                        SocialKind::Follow => (
                            "followed the creator",
                            "followedCreator",
                            PointAction::Follow,
                            "follow",
                        ),
                        SocialKind::Share => {
                            ("shared the LIVE", "sharedLive", PointAction::Share, "share")
                        }
                        SocialKind::Repost => {
                            ("reposted", "reposted", PointAction::Manual, "repost")
                        }
                        // An unconfirmed social action is shown as a generic
                        // social event and awards nothing: it is never counted
                        // as a follow or a share.
                        SocialKind::Other | SocialKind::Unknown => (
                            "performed a social action",
                            "socialAction",
                            PointAction::Manual,
                            "social",
                        ),
                    };
                Some((
                    json!({
                        "kind": "social",
                        "author": unique_id,
                        "nickname": user.nickname,
                        "text": text,
                        "i18nKey": i18n_key,
                        "i18nParams": {}
                    }),
                    point_action,
                    base_options(),
                    reason,
                ))
            }
            tiktools_tiktok::events::CanonicalLiveEvent::Subscribe(subscribe) => Some((
                json!({
                    "kind": "subscribe",
                    "author": unique_id,
                    "nickname": user.nickname,
                    "text": "subscribed to the creator",
                    "subMonth": subscribe.sub_month,
                    "i18nKey": "subscribed",
                    "i18nParams": {"subMonth": subscribe.sub_month}
                }),
                // No points action is defined for subscriptions; the
                // automation event above is the integration surface.
                PointAction::Manual,
                base_options(),
                "subscribe",
            )),
            tiktools_tiktok::events::CanonicalLiveEvent::Envelope(envelope) => {
                let author = clean_unique_id(&envelope.send_user_name)
                    .or_else(|| {
                        (!envelope.send_user_id.is_empty()).then(|| envelope.send_user_id.clone())
                    })
                    .unwrap_or_else(|| "viewer".to_owned());
                let text = if envelope.diamond_count > 0 {
                    format!("sent a red envelope ({})", envelope.diamond_count)
                } else {
                    "sent a red envelope".to_owned()
                };
                let mut ui_event = json!({
                    "kind": "envelope",
                    "author": author,
                    "nickname": envelope.send_user_name,
                    "text": text,
                    "diamondCount": envelope.diamond_count,
                    "peopleCount": envelope.people_count,
                    "i18nKey": "envelopeSent",
                    "i18nParams": {"diamondCount": envelope.diamond_count, "peopleCount": envelope.people_count}
                });
                if let Some(avatar_url) = envelope.send_user_avatar_url.as_ref() {
                    ui_event["avatarUrl"] = json!(avatar_url);
                }
                Some((ui_event, PointAction::Manual, base_options(), "envelope"))
            }
            tiktools_tiktok::events::CanonicalLiveEvent::Control(control) => {
                use tiktools_tiktok::events::ControlKind;
                let author = context
                    .and_then(|context| clean_unique_id(&context.unique_id))
                    .unwrap_or_else(|| "viewer".to_owned());
                let kind = tiktools_tiktok::events::classify_control_action(control.action);
                let kind_name = control_kind_name(kind);
                let text = if !control.tips.is_empty() {
                    control.tips.clone()
                } else if !control.float_text.is_empty() {
                    control.float_text.clone()
                } else if !control.perception_audience_text.is_empty() {
                    control.perception_audience_text.clone()
                } else {
                    match kind {
                        ControlKind::StreamPaused => "stream paused",
                        ControlKind::StreamUnpaused => "stream resumed",
                        ControlKind::StreamEnded => "stream ended",
                        ControlKind::StreamSuspended => "stream suspended",
                        ControlKind::Other | ControlKind::Unknown => "stream control",
                    }
                    .to_owned()
                };
                Some((
                    json!({
                        "kind": "control",
                        "author": author.clone(),
                        "nickname": author,
                        "text": text,
                        "controlKind": kind_name,
                        "action": control.action,
                        "i18nKey": "control",
                        "i18nParams": {"kind": kind_name, "action": control.action}
                    }),
                    PointAction::Manual,
                    base_options(),
                    "control",
                ))
            }
            tiktools_tiktok::events::CanonicalLiveEvent::Question(question) => Some((
                json!({
                    "kind": "question",
                    "author": unique_id,
                    "nickname": user.nickname,
                    "text": question.content,
                    "questionId": question.question_id,
                    "i18nKey": "questionMessage",
                    "i18nParams": {"content": question.content}
                }),
                PointAction::Manual,
                base_options(),
                "question",
            )),
            tiktools_tiktok::events::CanonicalLiveEvent::RoomPin(pin) => {
                let text = match pin.action {
                    1 => "pinned a message",
                    2 => "unpinned a message",
                    _ => "updated a pinned message",
                };
                Some((
                    json!({
                        "kind": "room_pin",
                        "author": unique_id,
                        "nickname": user.nickname,
                        "text": text,
                        "pinMsgId": pin.pin_msg_id,
                        "pinnedMethod": pin.pinned_method,
                        "i18nKey": "roomPin",
                        "i18nParams": {"action": pin.action, "pinMsgId": pin.pin_msg_id}
                    }),
                    PointAction::Manual,
                    base_options(),
                    "room_pin",
                ))
            }
            tiktools_tiktok::events::CanonicalLiveEvent::Room(room) => {
                let author = context
                    .and_then(|context| clean_unique_id(&context.unique_id))
                    .unwrap_or_else(|| "viewer".to_owned());
                let mut ui_event = json!({
                    "kind": "room_notice",
                    "author": author.clone(),
                    "nickname": author,
                    "text": room.content,
                    "i18nKey": "roomNotice",
                    "i18nParams": {"content": room.content}
                });
                if let Some(icon_url) = room.icon_url.as_ref() {
                    ui_event["iconUrl"] = json!(icon_url);
                }
                Some((ui_event, PointAction::Manual, base_options(), "room_notice"))
            }
            tiktools_tiktok::events::CanonicalLiveEvent::Banner(banner) => {
                let author = context
                    .and_then(|context| clean_unique_id(&context.unique_id))
                    .unwrap_or_else(|| "viewer".to_owned());
                let text = if !banner.display_text.is_empty() {
                    banner.display_text.clone()
                } else {
                    banner.describe.clone()
                };
                Some((
                    json!({
                        "kind": "banner",
                        "author": author.clone(),
                        "nickname": author,
                        "text": text.clone(),
                        "i18nKey": "banner",
                        "i18nParams": {"content": text}
                    }),
                    PointAction::Manual,
                    base_options(),
                    "banner",
                ))
            }
            tiktools_tiktok::events::CanonicalLiveEvent::GoalUpdate(goal) => {
                let author = clean_unique_id(&goal.contributor_display_id)
                    .or_else(|| {
                        (!goal.contributor_id_str.is_empty())
                            .then(|| goal.contributor_id_str.clone())
                    })
                    .unwrap_or_else(|| "viewer".to_owned());
                let text = if !goal.goal_description.is_empty() {
                    goal.goal_description.clone()
                } else {
                    format!(
                        "contributed {} (score {})",
                        goal.contribute_count, goal.contribute_score
                    )
                };
                let mut ui_event = json!({
                    "kind": "goal_update",
                    "author": author,
                    "nickname": goal.contributor_display_id,
                    "text": text,
                    "contributeCount": goal.contribute_count,
                    "contributeScore": goal.contribute_score,
                    "i18nKey": "goalUpdate",
                    "i18nParams": {"contributeCount": goal.contribute_count, "contributeScore": goal.contribute_score}
                });
                if let Some(avatar_url) = goal.contributor_avatar_url.as_ref() {
                    ui_event["avatarUrl"] = json!(avatar_url);
                }
                Some((ui_event, PointAction::Manual, base_options(), "goal_update"))
            }
            tiktools_tiktok::events::CanonicalLiveEvent::LinkMic(linkmic) => {
                let author = if linkmic.user_id != 0 {
                    linkmic.user_id.to_string()
                } else {
                    "viewer".to_owned()
                };
                let text = if !linkmic.tips.is_empty() {
                    linkmic.tips.clone()
                } else if !linkmic.prompts.is_empty() {
                    linkmic.prompts.clone()
                } else {
                    "link microphone event".to_owned()
                };
                Some((
                    json!({
                        "kind": "link_mic",
                        "author": author.clone(),
                        "nickname": author,
                        "text": text,
                        "i18nKey": "linkMic",
                        "i18nParams": {"messageType": linkmic.message_type, "matchType": linkmic.match_type}
                    }),
                    PointAction::Manual,
                    base_options(),
                    "link_mic",
                ))
            }
            // New upstream system/link-mic events are parsed but not yet feed automation types.
            _ => None,
        }?;
        // The feed card renders the avatar only when present; omitting the
        // key (instead of a null) keeps the UI shape identical to before
        // for events TikTok sends without a user image.
        if let Some(avatar_url) = user.avatar_url.as_ref() {
            ui_event["avatarUrl"] = json!(avatar_url);
        }
        if let Some(is_subscriber) = user.is_subscriber {
            ui_event["isSubscriber"] = json!(is_subscriber);
        }
        if let Some(is_moderator) = user.is_moderator {
            ui_event["isModerator"] = json!(is_moderator);
        }
        // Stable message identity: TikTok replays recent messages as
        // history when the connection drops and rejoins, so the same
        // event can arrive twice. The frontend keys its dedup cache on
        // `msgId` to drop the replay instead of re-triggering the
        // event. String form keeps large snowflake ids JS-safe.
        if let Some(object) = ui_event.as_object_mut() {
            if let Some(context) = context {
                object.insert("roomId".to_owned(), json!(context.room_id));
                object.insert("creatorId".to_owned(), json!(context.unique_id));
            }
            object.insert("sourceType".to_owned(), json!(format!("tiktok.{reason}")));
            object.insert("msgId".to_owned(), json!(event.msg_id().to_string()));
            object.insert("isHistory".to_owned(), json!(event.is_history()));
        }
        Some((ui_event, action, options, reason))
    }
    #[cfg(feature = "native-tiktok")]
    #[cfg(test)]
    pub(crate) fn normalize_native_event(
        &self,
        event: &NativeLiveEvent,
    ) -> Option<serde_json::Value> {
        let context =
            recover_rwlock_read(&self.connection_context, "connection context").clone()?;
        context.creator_verified.then_some(())?;
        self.normalize_native_event_with_context(event, Some(&context))
    }

    #[cfg(feature = "native-tiktok")]
    pub(crate) fn normalize_native_event_with_context(
        &self,
        event: &NativeLiveEvent,
        context: Option<&LiveContext>,
    ) -> Option<serde_json::Value> {
        let (event_type, data, user) = match &event.base {
            tiktools_tiktok::events::CanonicalLiveEvent::Chat(chat) => {
                let parsed_command = crate::contracts::parse_chat_command(&chat.comment);
                (
                    "tiktok.chat",
                    serde_json::to_value(crate::contracts::ChatAutomationData {
                        comment: chat.comment.clone(),
                        emotes: automation_emotes(&chat.emotes),
                        command: parsed_command.as_ref().map(|parsed| parsed.command.clone()),
                        args: parsed_command.as_ref().map(|parsed| parsed.args.clone()),
                        prefix: parsed_command
                            .as_ref()
                            .map(|parsed| parsed.prefix.to_string()),
                        method: event.method().to_owned(),
                        msg_id: event.msg_id().to_string(),
                        is_history: event.is_history(),
                    })
                    .expect("chat automation data must serialize"),
                    Some(user_value(&chat.user)),
                )
            }
            tiktools_tiktok::events::CanonicalLiveEvent::EmoteChat(chat) => (
                "tiktok.emote_chat",
                serde_json::to_value(crate::contracts::EmoteChatAutomationData {
                    emotes: automation_emotes(&chat.emotes),
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("emote chat automation data must serialize"),
                Some(user_value(&chat.user)),
            ),
            tiktools_tiktok::events::CanonicalLiveEvent::Gift(gift) => (
                "tiktok.gift",
                serde_json::to_value(crate::contracts::GiftAutomationData {
                    aggregation: None,
                    gift_id: gift.gift_id.to_string(),
                    gift_name: event.gift_name().unwrap_or("Gift").to_owned(),
                    diamond_count: event.gift_diamond_count().unwrap_or(gift.diamond_count),
                    repeat_count: gift.repeat_count,
                    combo_count: gift.combo_count,
                    group_id: gift.group_id.to_string(),
                    repeat_end: gift.repeat_end,
                    streakable: event.gift_streakable(),
                    gift_icon_url: event.gift_icon_url().map(str::to_owned),
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("gift automation data must serialize"),
                Some(user_value(&gift.user)),
            ),
            tiktools_tiktok::events::CanonicalLiveEvent::Like(like) => (
                "tiktok.like",
                serde_json::to_value(crate::contracts::LikeAutomationData {
                    aggregation: None,
                    count: like.count,
                    total: like.total,
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("like automation data must serialize"),
                Some(user_value(&like.user)),
            ),
            tiktools_tiktok::events::CanonicalLiveEvent::Member(member) => (
                "tiktok.join",
                serde_json::to_value(crate::contracts::MemberAutomationData {
                    member_count: member.member_count,
                    action: member.action,
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("member automation data must serialize"),
                Some(user_value(&member.user)),
            ),
            tiktools_tiktok::events::CanonicalLiveEvent::Social(social) => (
                match tiktools_tiktok::events::classify_social_action(social.action) {
                    tiktools_tiktok::events::SocialKind::Follow => "tiktok.follow",
                    tiktools_tiktok::events::SocialKind::Share => "tiktok.share",
                    tiktools_tiktok::events::SocialKind::Repost => "tiktok.repost",
                    tiktools_tiktok::events::SocialKind::Other
                    | tiktools_tiktok::events::SocialKind::Unknown => "tiktok.social",
                },
                serde_json::to_value(crate::contracts::SocialAutomationData {
                    action: social.action,
                    follow_count: social.follow_count,
                    share_count: social.share_count,
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("social automation data must serialize"),
                Some(user_value(&social.user)),
            ),
            tiktools_tiktok::events::CanonicalLiveEvent::RoomUser(room) => (
                "tiktok.room_stats",
                serde_json::to_value(crate::contracts::RoomStatsAutomationData {
                    viewers: room.total,
                    total_users: room.total_user,
                    popularity: room.popularity,
                    anonymous: room.anonymous,
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("room stats automation data must serialize"),
                None,
            ),
            tiktools_tiktok::events::CanonicalLiveEvent::Subscribe(subscribe) => (
                "tiktok.subscribe",
                serde_json::to_value(crate::contracts::SubscribeAutomationData {
                    sub_month: subscribe.sub_month,
                    subscribe_type: subscribe.subscribe_type,
                    old_subscribe_status: subscribe.old_subscribe_status,
                    subscribing_status: subscribe.subscribing_status,
                    exhibition_type: subscribe.exhibition_type,
                    message_type: subscribe.message_type,
                    gift_source: subscribe.gift_source,
                    message_display_style: subscribe.message_display_style,
                    is_send: subscribe.is_send,
                    is_custom: subscribe.is_custom,
                    package_id: subscribe.package_id.clone(),
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("subscribe automation data must serialize"),
                Some(user_value(&subscribe.user)),
            ),
            tiktools_tiktok::events::CanonicalLiveEvent::Envelope(envelope) => (
                "tiktok.envelope",
                serde_json::to_value(crate::contracts::EnvelopeAutomationData {
                    envelope_id: envelope.envelope_id.clone(),
                    envelope_idc: envelope.envelope_idc.clone(),
                    business_type: envelope.business_type,
                    display: envelope.display,
                    diamond_count: envelope.diamond_count,
                    people_count: envelope.people_count,
                    unpack_at: envelope.unpack_at,
                    send_user_name: envelope.send_user_name.clone(),
                    send_user_id: envelope.send_user_id.clone(),
                    send_user_avatar_url: envelope.send_user_avatar_url.clone(),
                    create_at: envelope.create_at.clone(),
                    room_id: envelope.room_id.clone(),
                    follow_show_status: envelope.follow_show_status,
                    skin_id: envelope.skin_id,
                    vote_count: envelope.vote_count,
                    super_fan_count: envelope.super_fan_count,
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("envelope automation data must serialize"),
                None,
            ),
            tiktools_tiktok::events::CanonicalLiveEvent::Control(control) => (
                "tiktok.control",
                serde_json::to_value(crate::contracts::ControlAutomationData {
                    action: control.action,
                    kind: control_kind_name(tiktools_tiktok::events::classify_control_action(
                        control.action,
                    ))
                    .to_owned(),
                    tips: control.tips.clone(),
                    float_text: control.float_text.clone(),
                    float_style: control.float_style,
                    perception_audience_text: control.perception_audience_text.clone(),
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("control automation data must serialize"),
                None,
            ),
            tiktools_tiktok::events::CanonicalLiveEvent::Question(question) => (
                "tiktok.question",
                serde_json::to_value(crate::contracts::QuestionAutomationData {
                    question_id: question.question_id,
                    content: question.content.clone(),
                    answer_status: question.answer_status,
                    create_time: question.create_time,
                    create_from: question.create_from,
                    answer_from: question.answer_from,
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("question automation data must serialize"),
                Some(user_value(&question.user)),
            ),
            tiktools_tiktok::events::CanonicalLiveEvent::RoomPin(pin) => (
                "tiktok.room_pin",
                // The pinned payload is not recursed into: the pin scalars
                // identify it, and the operator rides the envelope `user`.
                serde_json::to_value(crate::contracts::RoomPinAutomationData {
                    action: pin.action,
                    pinned_method: pin.pinned_method.clone(),
                    pin_time: pin.pin_time,
                    display_duration: pin.display_duration,
                    pin_msg_id: pin.pin_msg_id,
                    ec_streamer_key: pin.ec_streamer_key.clone(),
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("room pin automation data must serialize"),
                Some(user_value(&pin.operator)),
            ),
            tiktools_tiktok::events::CanonicalLiveEvent::Room(room) => (
                "tiktok.room_notice",
                serde_json::to_value(crate::contracts::RoomAutomationData {
                    content: room.content.clone(),
                    source: room.source,
                    scene: room.scene.clone(),
                    sub_scene: room.sub_scene.clone(),
                    is_welcome: room.is_welcome,
                    support_landscape: room.support_landscape,
                    show_duration_ms: room.show_duration_ms,
                    schema: room.schema.clone(),
                    signature: room.signature.clone(),
                    signature_version: room.signature_version.clone(),
                    icon_url: room.icon_url.clone(),
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("room notice automation data must serialize"),
                None,
            ),
            tiktools_tiktok::events::CanonicalLiveEvent::Banner(banner) => (
                "tiktok.banner",
                serde_json::to_value(crate::contracts::BannerAutomationData {
                    display_text: banner.display_text.clone(),
                    describe: banner.describe.clone(),
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("banner automation data must serialize"),
                None,
            ),
            tiktools_tiktok::events::CanonicalLiveEvent::GoalUpdate(goal) => (
                "tiktok.goal_update",
                serde_json::to_value(crate::contracts::GoalUpdateAutomationData {
                    contributor_id: goal.contributor_id,
                    contributor_id_str: goal.contributor_id_str.clone(),
                    contributor_display_id: goal.contributor_display_id.clone(),
                    contributor_avatar_url: goal.contributor_avatar_url.clone(),
                    contribute_count: goal.contribute_count,
                    contribute_score: goal.contribute_score,
                    gift_repeat_count: goal.gift_repeat_count,
                    update_source: goal.update_source,
                    goal_extra: goal.goal_extra.clone(),
                    goal_id: goal.goal_id,
                    goal_id_str: goal.goal_id_str.clone(),
                    goal_type: goal.goal_type,
                    goal_status: goal.goal_status,
                    goal_description: goal.goal_description.clone(),
                    indicator_key: goal.indicator_key.clone(),
                    indicator_op: goal.indicator_op,
                    contribute_subgoal: goal
                        .contribute_subgoal
                        .as_ref()
                        .map(goal_subgoal_automation),
                    sub_goals: goal.sub_goals.iter().map(goal_subgoal_automation).collect(),
                    pin_info: goal.pin_info.as_ref().map(goal_pin_automation),
                    stats_total_coins: goal.stats_total_coins,
                    stats_total_contributor: goal.stats_total_contributor,
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("goal update automation data must serialize"),
                None,
            ),
            tiktools_tiktok::events::CanonicalLiveEvent::LinkMic(linkmic) => (
                "tiktok.link_mic",
                serde_json::to_value(crate::contracts::LinkMicAutomationData {
                    message_type: linkmic.message_type,
                    anchor_linkmic_id: linkmic.anchor_linkmic_id,
                    anchor_linkmic_id_str: linkmic.anchor_linkmic_id_str.clone(),
                    user_id: linkmic.user_id,
                    fan_ticket: linkmic.fan_ticket,
                    total_linkmic_fan_ticket: linkmic.total_linkmic_fan_ticket,
                    channel_id: linkmic.channel_id,
                    layout: linkmic.layout,
                    vendor: linkmic.vendor,
                    dimension: linkmic.dimension,
                    theme: linkmic.theme.clone(),
                    invite_uid: linkmic.invite_uid,
                    answer: linkmic.answer,
                    start_time: linkmic.start_time,
                    start_time_ms: linkmic.start_time_ms,
                    duration: linkmic.duration,
                    match_type: linkmic.match_type,
                    win: linkmic.win,
                    show_popup: linkmic.show_popup,
                    prompts: linkmic.prompts.clone(),
                    to_user_id: linkmic.to_user_id,
                    linkmic_layout: linkmic.linkmic_layout,
                    from_user_id: linkmic.from_user_id,
                    tips: linkmic.tips.clone(),
                    confluence_type: linkmic.confluence_type,
                    from_room_id: linkmic.from_room_id,
                    invite_type: linkmic.invite_type,
                    sub_type: linkmic.sub_type,
                    rival_anchor_id: linkmic.rival_anchor_id,
                    rival_linkmic_id: linkmic.rival_linkmic_id,
                    rival_linkmic_id_str: linkmic.rival_linkmic_id_str.clone(),
                    sec_invite_uid: linkmic.sec_invite_uid,
                    scene: linkmic.scene,
                    sec_apply_uid: linkmic.sec_apply_uid,
                    sec_from_user_id: linkmic.sec_from_user_id.clone(),
                    sec_to_user_id: linkmic.sec_to_user_id.clone(),
                    reply_type: linkmic.reply_type,
                    reply_prompts: linkmic.reply_prompts.clone(),
                    fan_ticket_icon_type: linkmic.fan_ticket_icon_type,
                    linked_users: linkmic.linked_users.iter().map(automation_user).collect(),
                    method: event.method().to_owned(),
                    msg_id: event.msg_id().to_string(),
                    is_history: event.is_history(),
                })
                .expect("link mic automation data must serialize"),
                None,
            ),
            // New upstream system/link-mic events are parsed but not yet automation types.
            _ => return None,
        };
        Some(match context {
            Some(context) => {
                self.make_automation_event_with_context(event_type, data, user, context)
            }
            None => self.make_automation_event_without_context(event_type, data, user),
        })
    }
    pub(crate) fn make_automation_event_without_context(
        &self,
        event_type: &str,
        data: serde_json::Value,
        user: Option<serde_json::Value>,
    ) -> serde_json::Value {
        json!({
                "id": format!("{}-{}", event_type.replace('.', "-"), self.next_sequence()),
                "type": event_type,
                "timestamp": now_millis(),
                "data": data,
                "user": user
        })
    }
    pub(crate) fn make_automation_event_with_context(
        &self,
        event_type: &str,
        data: serde_json::Value,
        user: Option<serde_json::Value>,
        context: &LiveContext,
    ) -> serde_json::Value {
        let mut event = json!({
            "id": format!("{}-{}", event_type.replace('.', "-"), self.next_sequence()),
            "type": event_type,
            "timestamp": now_millis(),
            "connectionId": context.connection_id,
            "creator": {"uniqueId": context.unique_id, "roomId": context.room_id},
            "data": data
        });
        if let Some(user) = user {
            event["user"] = user;
        }
        event
    }
}

#[cfg(all(test, feature = "native-tiktok"))]
mod regression_tests {
    use super::*;
    use crate::ipc::messages::HostMessage;
    use crate::{HostEmitter, recover_rwlock_read, recover_rwlock_write};
    use std::sync::Arc;
    struct Emitter;
    impl HostEmitter for Emitter {
        fn emit(&self, _: HostMessage) {}
    }

    /// Full native path: TikTok LikeEvent -> dedup -> packet delta totals ->
    /// normalized tiktok.like -> filter/cooldown -> REAL core.log action.
    /// No browser mock and no LIVE network connection required.
    #[tokio::test]
    async fn e2e_batched_likes_trigger_saved_150_goals_without_breaking_old_templates() {
        use tiktools_tiktok::events::{CanonicalLiveEvent, EventMetadata, EventUser, LikeEvent};

        let core = Arc::new(AppCore::new(Arc::new(Emitter)));
        *recover_rwlock_write(&core.connection_context, "test context") = Some(LiveContext {
            unique_id: "batch-test-creator".into(),
            room_id: "batch-test-room".into(),
            connection_id: "batch-test-connection".into(),
            creator_verified: true,
        });
        core.automation.replace_snapshot(&json!({
            "actions": [
                {"id": "log-global", "name": "Global goal", "enabled": true,
                 "typeId": "core.log", "config": {"message": "150 observed room likes"}},
                {"id": "log-user", "name": "Viewer goal", "enabled": true,
                 "typeId": "core.log", "config": {"message": "150 observed viewer likes"}},
                {"id": "log-packet", "name": "Legacy packet", "enabled": true,
                 "typeId": "core.log", "config": {"message": "one batch of 150+ likes"}}
            ],
            "events": [
                {"id": "goal-global", "name": "First 150 global", "enabled": true,
                 "trigger": "tiktok.like", "cooldownMs": 0, "actionIds": ["log-global"],
                 "filters": [
                    {"path": "event.data.aggregation.global.previous", "operator": "lt", "value": "150"},
                    {"path": "event.data.aggregation.global.total", "operator": "gte", "value": "150"}
                 ]},
                {"id": "goal-user", "name": "First 150 viewer", "enabled": true,
                 "trigger": "tiktok.like", "cooldownMs": 0, "actionIds": ["log-user"],
                 "filters": [
                    {"path": "event.data.aggregation.user.previous", "operator": "lt", "value": "150"},
                    {"path": "event.data.aggregation.user.total", "operator": "gte", "value": "150"}
                 ]},
                {"id": "legacy-count", "name": "Original packet count", "enabled": true,
                 "trigger": "tiktok.like", "cooldownMs": 0, "actionIds": ["log-packet"],
                 "filters": [
                    {"path": "event.data.count", "operator": "gte", "value": "150"}
                 ]}
            ]
        }));

        // TikTok deltas: 45 + 60 + 45 reaches the first 150-like
        // milestone; a later batch of 300 must not refire one-shot
        // goals. TikTok's independent room snapshot is not summed.
        let mut last_event = None;
        for (index, count) in [45_u64, 60, 45, 300].into_iter().enumerate() {
            let event = NativeLiveEvent {
                base: CanonicalLiveEvent::Like(LikeEvent {
                    user: EventUser {
                        id: 8877123,
                        ..Default::default()
                    },
                    count,
                    total: 50_000 + count,
                }),
                metadata: EventMetadata {
                    method: "WebcastLikeMessage".into(),
                    msg_id: 900_001 + index as u64,
                    is_history: false,
                },
                gift: None,
            };
            last_event = Some(event.clone());
            core.handle_live_event(event).await;
        }

        // Feed rows carry the authoritative viewer total while preserving
        // the original packet size in likeCount and translation parameters.
        // The feed is a projection: none of these visual fields rewrites the
        // raw automation events or points accounting.
        let feed = core.events.feed_backfill(0, 32);
        assert_eq!(feed.events.len(), 4);
        for (row, (delta, cumulative)) in
            feed.events
                .iter()
                .zip([(45_u64, 45_u64), (60, 105), (45, 150), (300, 450)])
        {
            assert_eq!(row.event["kind"], "like");
            assert_eq!(row.event["likeCount"], delta);
            assert_eq!(row.event["i18nParams"]["count"], delta);
            assert_eq!(row.event["likeUserTotal"], cumulative);
            assert_eq!(row.event["likeViewerKey"], "8877123");
        }

        // The top-likes ranking is maintained by the native core even
        // though the visible feed can fold or discard individual rows.
        let context = LiveContext {
            unique_id: "batch-test-creator".into(),
            room_id: "batch-test-room".into(),
            connection_id: "batch-test-connection".into(),
            creator_verified: true,
        };
        let leaders = core.live_totals.like_leaderboard(&context);
        assert_eq!(leaders.len(), 1);
        assert_eq!(leaders[0]["rank"], 1);
        assert_eq!(leaders[0]["score"], 450);
        assert_eq!(leaders[0]["userId"], "8877123");

        let runs = tokio::time::timeout(std::time::Duration::from_secs(5), async {
            loop {
                let runs = core.automation.recent_runs();
                if runs.len() >= 3 {
                    break runs;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("native like batches must execute the three legacy actions");

        let count_runs = |id: &str| {
            runs.iter()
                .filter(|run| run["eventId"] == id && run["status"] == "ok" && run["test"] == false)
                .count()
        };
        assert_eq!(
            count_runs("goal-global"),
            1,
            "global 150-like goal runs once when accumulated likes reach 150"
        );
        assert_eq!(
            count_runs("goal-user"),
            1,
            "per-viewer 150-like goal runs once when this viewer reaches 150"
        );
        assert_eq!(
            count_runs("legacy-count"),
            1,
            "legacy count >= 150 filter runs for the final 300-like batch"
        );

        // Replaying the same TikTok packet never double-counts.
        core.handle_live_event(last_event.expect("simulated batch"))
            .await;
        let stable = core.automation.recent_runs();
        assert_eq!(stable.len(), 3, "replayed message id must not double-count");
        core.shutdown().await;
    }

    #[tokio::test]
    async fn deeply_nested_live_gift_reaches_ui_and_original_automation() {
        let core = Arc::new(AppCore::new(Arc::new(Emitter)));
        core.events.bind_live_generation(7, "fixture-creator");
        *recover_rwlock_write(&core.connection_context, "test context") = Some(LiveContext {
            unique_id: "fixture-creator".into(),
            room_id: "fixture-room".into(),
            connection_id: "connection-7".into(),
            creator_verified: true,
        });
        let mut receiver = core.events.subscribe_projection();
        let events = tiktools_tiktok::events::decode_batch(
            include_bytes!("../../../tiktools-tiktok/tests/fixtures/deep-gift.batch.pb"),
            &mut std::collections::HashMap::new(),
        )
        .unwrap();
        assert_eq!(events.len(), 1);
        let mut gift = events.into_iter().next().unwrap();
        let captured = recover_rwlock_read(&core.connection_context, "test context")
            .clone()
            .unwrap();
        *recover_rwlock_write(&core.connection_context, "test context") = Some(LiveContext {
            unique_id: "other-creator".into(),
            room_id: "other-room".into(),
            connection_id: "connection-8".into(),
            creator_verified: true,
        });
        let (old_ui, _, _, _) = core.ui_event_and_points(&gift, Some(&captured)).unwrap();
        assert_eq!(old_ui["creatorId"], "fixture-creator");
        assert_eq!(old_ui["roomId"], "fixture-room");
        let (unknown_ui, _, _, _) = core.ui_event_and_points(&gift, None).unwrap();
        assert!(unknown_ui.get("creatorId").is_none());
        assert!(unknown_ui.get("roomId").is_none());
        *recover_rwlock_write(&core.connection_context, "test context") = Some(captured);
        let effect = core
            .prepare_live_event_with_generation(gift.clone(), Some(7))
            .unwrap();
        core.route_live_competition_command(&effect).await;
        core.route_live_competition_score(&effect).await;
        core.apply_live_effect(effect).await;
        let scoped = core
            .events
            .creator_feed("fixture-creator", None, 0, 64, 2048)
            .unwrap();
        assert_eq!(scoped.events.len(), 1);
        assert_eq!(scoped.events[0].kind, "gift");
        assert!(
            core.events
                .creator_feed("other-creator", None, 0, 64, 2048)
                .unwrap()
                .events
                .is_empty()
        );
        // A context from a later generation must never attribute an older
        // stamped event to that later creator, even if the ID matches.
        *recover_rwlock_write(&core.connection_context, "test context") = Some(LiveContext {
            unique_id: "fixture-creator".into(),
            room_id: "new-room".into(),
            connection_id: "connection-8".into(),
            creator_verified: true,
        });
        gift.metadata.msg_id += 1;
        assert!(
            core.prepare_live_event_with_generation(gift.clone(), Some(7))
                .is_some()
        );
        // Missing context also remains available only to the unscoped feed.
        *recover_rwlock_write(&core.connection_context, "test context") = None;
        gift.metadata.msg_id += 1;
        assert!(
            core.prepare_live_event_with_generation(gift, Some(7))
                .is_some()
        );
        assert_eq!(core.events.feed_backfill(0, 64).events.len(), 3);
        let after_context_loss = core
            .events
            .creator_feed("fixture-creator", scoped.stream_id.as_deref(), 1, 64, 2048)
            .unwrap();
        assert!(after_context_loss.events.is_empty());
        assert!(after_context_loss.gap);
        assert!(
            !core
                .events
                .creator_feed("other-creator", None, 0, 64, 2048)
                .unwrap()
                .gap
        );
        let mut gift_ui = false;
        let mut original = false;
        while let Ok(event) = receiver.try_recv() {
            match event {
                crate::events::DomainEvent::LiveUiEvent { event } => {
                    assert_eq!(event["kind"], "gift");
                    if event["msgId"] == "9007199254740994" {
                        gift_ui = true;
                    }
                }
                crate::events::DomainEvent::LiveEvent { event_type, .. }
                    if event_type == "tiktok.gift" =>
                {
                    original = true
                }
                _ => {}
            }
        }
        assert!(
            gift_ui && original,
            "gift reaches both original automation and live.ui-event"
        );
        core.shutdown().await;
    }

    #[tokio::test]
    async fn protobuf_gift_and_emotes_publish_both_ui_and_automation_contracts() {
        let core = Arc::new(AppCore::new(Arc::new(Emitter)));
        *recover_rwlock_write(&core.connection_context, "test context") = Some(LiveContext {
            unique_id: "creator".into(),
            room_id: "room".into(),
            connection_id: "connection".into(),
            creator_verified: true,
        });
        let fixtures: [(&str, &[u8], &str); 3] = [
            (
                "WebcastGiftMessage",
                include_bytes!("../../tests/fixtures/live/gift.pb"),
                "tiktok.gift",
            ),
            (
                "WebcastChatMessage",
                include_bytes!("../../tests/fixtures/live/chat-inline-emote.pb"),
                "tiktok.chat",
            ),
            (
                "WebcastEmoteChatMessage",
                include_bytes!("../../tests/fixtures/live/emote-chat.pb"),
                "tiktok.emote_chat",
            ),
        ];
        for (method, bytes, expected_type) in fixtures {
            let mut receiver = core.events.subscribe_projection();
            let base = ttl_live_events::decode_event(method, bytes);
            let event = NativeLiveEvent {
                base,
                metadata: tiktools_tiktok::events::EventMetadata {
                    method: method.into(),
                    msg_id: 9007199254740993,
                    is_history: false,
                },
                gift: None,
            };
            core.handle_live_event(event).await;
            let mut ui = None;
            let mut automation = None;
            while let Ok(event) = receiver.try_recv() {
                match event {
                    crate::events::DomainEvent::LiveUiEvent { event } => ui = Some(event),
                    crate::events::DomainEvent::LiveEvent { event, event_type }
                        if event_type == expected_type =>
                    {
                        automation = Some(event)
                    }
                    _ => {}
                }
            }
            let ui = ui.expect("UI delivery independent of automation execution");
            let automation = automation.expect("existing automation contract");
            assert_eq!(ui["msgId"], "9007199254740993");
            assert_eq!(ui["sourceType"], expected_type);
            assert_eq!(ui["roomId"], "room");
            assert_eq!(automation["data"]["msgId"], ui["msgId"]);
            if expected_type == "tiktok.gift" {
                assert!(ui["giftDetails"]["giftId"].is_string());
                assert_eq!(ui["giftDetails"]["giftId"], automation["data"]["giftId"]);
                assert!(ui["giftDetails"]["name"].is_string());
            } else {
                let emote = &ui["emotes"][0];
                assert!(emote["imageUrl"].is_string(), "camelCase imageUrl");
                assert!(emote.get("image_url").is_none());
                assert_eq!(ui["emotes"], automation["data"]["emotes"]);
            }
        }
        core.points.shutdown();
    }

    /// Every newly normalized kind reaches both the automation contract and
    /// the UI feed with its own type string, kind, and display payload.
    /// User-less kinds carry no envelope user and no points award.
    #[tokio::test]
    async fn new_live_event_kinds_publish_ui_and_automation_contracts() {
        use tiktools_tiktok::events::{
            BannerEvent, CanonicalLiveEvent, ChatEvent, ControlEvent, EnvelopeEvent, EventMetadata,
            EventUser, GoalPinInfo, GoalSubGoal, GoalUpdateEvent, LinkMicEvent, QuestionEvent,
            RoomEvent, RoomPinEvent, SocialEvent, SubscribeEvent,
        };

        let core = Arc::new(AppCore::new(Arc::new(Emitter)));
        let context = LiveContext {
            unique_id: "creator".into(),
            room_id: "room".into(),
            connection_id: "connection".into(),
            creator_verified: true,
        };
        let user = || EventUser {
            id: 42,
            unique_id: "alice".into(),
            nickname: "Alice".into(),
            ..Default::default()
        };
        let wrap = |base: CanonicalLiveEvent, method: &str, msg_id: u64| NativeLiveEvent {
            base,
            metadata: EventMetadata {
                method: method.into(),
                msg_id,
                is_history: false,
            },
            gift: None,
        };
        let cases: Vec<(NativeLiveEvent, &str, &str, bool)> = vec![
            (
                wrap(
                    CanonicalLiveEvent::Subscribe(SubscribeEvent {
                        user: user(),
                        sub_month: 3,
                        ..Default::default()
                    }),
                    "WebcastSubNotifyMessage",
                    1,
                ),
                "tiktok.subscribe",
                "subscribe",
                true,
            ),
            (
                wrap(
                    CanonicalLiveEvent::Envelope(EnvelopeEvent {
                        envelope_id: "env-1".into(),
                        diamond_count: 10,
                        people_count: 5,
                        send_user_name: "Bob".into(),
                        send_user_id: "7".into(),
                        ..Default::default()
                    }),
                    "WebcastEnvelopeMessage",
                    2,
                ),
                "tiktok.envelope",
                "envelope",
                false,
            ),
            (
                wrap(
                    CanonicalLiveEvent::Control(ControlEvent {
                        action: 3,
                        ..Default::default()
                    }),
                    "WebcastControlMessage",
                    3,
                ),
                "tiktok.control",
                "control",
                false,
            ),
            (
                wrap(
                    CanonicalLiveEvent::Question(QuestionEvent {
                        user: user(),
                        question_id: 9,
                        content: "Why?".into(),
                        ..Default::default()
                    }),
                    "WebcastQuestionNewMessage",
                    4,
                ),
                "tiktok.question",
                "question",
                true,
            ),
            (
                wrap(
                    CanonicalLiveEvent::RoomPin(RoomPinEvent {
                        operator: user(),
                        action: 1,
                        pinned_method: "WebcastChatMessage".into(),
                        pin_msg_id: 55,
                        pinned: Some(Box::new(CanonicalLiveEvent::Chat(ChatEvent {
                            user: user(),
                            comment: "pinned text".into(),
                            ..Default::default()
                        }))),
                        ..Default::default()
                    }),
                    "WebcastRoomPinMessage",
                    5,
                ),
                "tiktok.room_pin",
                "room_pin",
                true,
            ),
            (
                wrap(
                    CanonicalLiveEvent::Room(RoomEvent {
                        content: "Welcome notice".into(),
                        ..Default::default()
                    }),
                    "WebcastRoomMessage",
                    6,
                ),
                "tiktok.room_notice",
                "room_notice",
                false,
            ),
            (
                wrap(
                    CanonicalLiveEvent::Banner(BannerEvent {
                        display_text: "Sale".into(),
                        ..Default::default()
                    }),
                    "WebcastInRoomBannerMessage",
                    7,
                ),
                "tiktok.banner",
                "banner",
                false,
            ),
            (
                wrap(
                    CanonicalLiveEvent::GoalUpdate(GoalUpdateEvent {
                        contributor_id: 42,
                        contributor_display_id: "alice".into(),
                        contribute_count: 2,
                        contribute_score: 20,
                        contribute_subgoal: Some(GoalSubGoal {
                            gift_name: "Rose".into(),
                            ..Default::default()
                        }),
                        sub_goals: vec![GoalSubGoal {
                            progress: 3,
                            target: 10,
                            ..Default::default()
                        }],
                        pin_info: Some(GoalPinInfo {
                            pin: true,
                            ..Default::default()
                        }),
                        ..Default::default()
                    }),
                    "WebcastGoalUpdateMessage",
                    8,
                ),
                "tiktok.goal_update",
                "goal_update",
                false,
            ),
            (
                wrap(
                    CanonicalLiveEvent::LinkMic(LinkMicEvent {
                        user_id: 42,
                        fan_ticket: 12,
                        linked_users: vec![user()],
                        ..Default::default()
                    }),
                    "WebcastLinkMicMethod",
                    9,
                ),
                "tiktok.link_mic",
                "link_mic",
                false,
            ),
        ];
        for (event, expected_type, expected_kind, has_user) in cases {
            let automation = core
                .normalize_native_event_with_context(&event, Some(&context))
                .unwrap_or_else(|| panic!("{expected_type} must normalize"));
            assert_eq!(automation["type"], expected_type);
            assert_eq!(automation["data"]["msgId"], event.msg_id().to_string());
            assert_eq!(
                automation.get("user").is_some(),
                has_user,
                "{expected_type} user presence"
            );
            if has_user {
                assert_eq!(automation["user"]["uniqueId"], "alice");
            }
            let (ui, action, _options, reason) = core
                .ui_event_and_points(&event, Some(&context))
                .unwrap_or_else(|| panic!("{expected_type} must render in the feed"));
            assert_eq!(ui["kind"], expected_kind);
            assert_eq!(ui["sourceType"], expected_type);
            assert_eq!(ui["msgId"], event.msg_id().to_string());
            assert!(
                ui["author"]
                    .as_str()
                    .is_some_and(|author| !author.is_empty())
            );
            assert!(ui["text"].as_str().is_some_and(|text| !text.is_empty()));
            // Display-only kinds award no points directly.
            assert_eq!(action, crate::services::PointAction::Manual);
            assert_eq!(reason, expected_kind);
        }

        let repost = wrap(
            CanonicalLiveEvent::Social(SocialEvent {
                user: user(),
                action: 4,
                ..Default::default()
            }),
            "WebcastSocialMessage",
            90,
        );
        let automation = core
            .normalize_native_event_with_context(&repost, Some(&context))
            .expect("repost must normalize");
        assert_eq!(automation["type"], "tiktok.repost");
        assert_eq!(automation["data"]["action"], 4);
        let (ui, action, _options, reason) = core
            .ui_event_and_points(&repost, Some(&context))
            .expect("repost must render in the feed");
        assert_eq!(ui["kind"], "social");
        assert_eq!(ui["i18nKey"], "reposted");
        assert_eq!(ui["sourceType"], "tiktok.repost");
        assert_eq!(action, crate::services::PointAction::Manual);
        assert_eq!(reason, "repost");

        // Type-specific payload spot checks.
        let control = wrap(
            CanonicalLiveEvent::Control(ControlEvent {
                action: 1,
                ..Default::default()
            }),
            "WebcastControlMessage",
            10,
        );
        let automation = core
            .normalize_native_event_with_context(&control, Some(&context))
            .expect("control must normalize");
        assert_eq!(automation["data"]["kind"], "stream_paused");
        assert_eq!(automation["data"]["action"], 1);

        let pin = wrap(
            CanonicalLiveEvent::RoomPin(RoomPinEvent {
                operator: user(),
                pinned_method: "WebcastChatMessage".into(),
                pin_msg_id: 55,
                pinned: Some(Box::new(CanonicalLiveEvent::Chat(ChatEvent {
                    user: user(),
                    comment: "pinned text".into(),
                    ..Default::default()
                }))),
                ..Default::default()
            }),
            "WebcastRoomPinMessage",
            11,
        );
        let automation = core
            .normalize_native_event_with_context(&pin, Some(&context))
            .expect("room pin must normalize");
        assert_eq!(automation["data"]["pinnedMethod"], "WebcastChatMessage");
        assert_eq!(automation["data"]["pinMsgId"], 55);
        assert!(automation["data"].get("pinned").is_none());

        let goal = wrap(
            CanonicalLiveEvent::GoalUpdate(GoalUpdateEvent {
                contribute_count: 2,
                contribute_subgoal: Some(GoalSubGoal {
                    gift_name: "Rose".into(),
                    ..Default::default()
                }),
                sub_goals: vec![GoalSubGoal {
                    progress: 3,
                    target: 10,
                    ..Default::default()
                }],
                ..Default::default()
            }),
            "WebcastGoalUpdateMessage",
            12,
        );
        let automation = core
            .normalize_native_event_with_context(&goal, Some(&context))
            .expect("goal update must normalize");
        assert_eq!(automation["data"]["contributeSubgoal"]["giftName"], "Rose");
        assert_eq!(automation["data"]["subGoals"][0]["progress"], 3);
        assert_eq!(automation["data"]["subGoals"][0]["target"], 10);

        let linkmic = wrap(
            CanonicalLiveEvent::LinkMic(LinkMicEvent {
                linked_users: vec![user()],
                ..Default::default()
            }),
            "WebcastLinkMicMethod",
            13,
        );
        let automation = core
            .normalize_native_event_with_context(&linkmic, Some(&context))
            .expect("link mic must normalize");
        assert_eq!(automation["data"]["linkedUsers"][0]["uniqueId"], "alice");

        core.shutdown().await;
    }
}
