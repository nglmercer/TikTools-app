//! Projection of accepted live envelopes into automation and feed payloads.

use serde_json::{json, Map, Value};
use tiktools_live::{
    identity_key, LiveEnvelope, LivePayload, PlatformSessionSnapshot, SCHEMA_VERSION,
};

fn automation_data(event: &LiveEnvelope) -> Value {
    let mut data = match &event.payload {
        LivePayload::Chat { comment } => json!({
            "comment": comment,
            "emotes": [],
        }),
        LivePayload::Follow => json!({"action":1,"followCount":0,"shareCount":0}),
        LivePayload::Subscription {
            tier,
            months,
            gifted,
        } => json!({
            "action":3,
            "memberCount":0,
            "tier":tier,
            "months":months,
            "gifted":gifted,
        }),
        LivePayload::Gift {
            id,
            name,
            count,
            unit,
            amount,
        } => json!({
            "giftId":id,
            "giftName":name,
            "diamondCount":0,
            "repeatCount":count,
            "comboCount":count,
            "groupId":"",
            "repeatEnd":true,
            "streakable":false,
            "unit":unit,
            "amount":amount,
        }),
        LivePayload::Like { count, total } => json!({
            "count":count,
            "total":total.unwrap_or(*count),
        }),
        LivePayload::Share { count } => json!({"action":2,"followCount":0,"shareCount":count}),
        LivePayload::Join => json!({"action":0,"memberCount":0}),
        LivePayload::RoomStats {
            viewers,
            total_users,
        } => json!({
            "viewers":viewers,
            "totalUsers":total_users.unwrap_or(*viewers),
            "popularity":0,
            "anonymous":0,
        }),
        LivePayload::Connected | LivePayload::Disconnected => json!({
            "uniqueId": identity_key(&event.platform, &event.channel.id),
            "roomId": event.channel.room_id,
        }),
    };
    if let Some(object) = data.as_object_mut() {
        object.insert("method".into(), json!(event.payload.event_type()));
        object.insert(
            "msgId".into(),
            json!(event.source_event_id.as_deref().unwrap_or("")),
        );
        object.insert("isHistory".into(), json!(event.is_history));
    }
    data
}

pub(super) fn ui_event(event: &LiveEnvelope, correlation: &str) -> Option<Value> {
    let user = event.user.as_ref()?;
    let (kind, text, key, params) = match &event.payload {
        LivePayload::Chat { comment } => (
            "chat",
            comment.clone(),
            "chatMessage",
            json!({"comment":comment}),
        ),
        LivePayload::Gift {
            name,
            count,
            unit,
            amount,
            ..
        } => (
            "gift",
            format!("sent {count}× {name} ({amount} {unit})"),
            "platformGiftSent",
            json!({"count":count,"giftName":name,"amount":amount,"unit":unit}),
        ),
        LivePayload::Subscription { .. } => (
            "member",
            "subscribed".to_owned(),
            "platformSubscribed",
            json!({}),
        ),
        LivePayload::Follow => (
            "social",
            "followed the creator".to_owned(),
            "followedCreator",
            json!({}),
        ),
        LivePayload::Share { .. } => (
            "social",
            "shared the live".to_owned(),
            "sharedLive",
            json!({}),
        ),
        LivePayload::Join => (
            "member",
            "joined the live".to_owned(),
            "joinedLive",
            json!({}),
        ),
        LivePayload::Like { count, .. } => (
            "like",
            format!("sent {count} likes"),
            "likeSent",
            json!({"count":count}),
        ),
        _ => return None,
    };
    let mut ui = json!({
        "kind":kind,
        "author":user.key(),
        "nickname":user.display_name,
        "avatarUrl":user.avatar_url,
        "text":text,
        "platform":event.platform,
        "sourceType":event.payload.event_type(),
        "msgId":event.source_event_id,
        "roomId":event.channel.room_id,
        "creatorId":identity_key(&event.platform,&event.channel.id),
        "correlationId":correlation,
        "isHistory":event.is_history,
        "i18nKey":key,
        "i18nParams":params,
    });
    if let LivePayload::Gift {
        id,
        name,
        count,
        unit,
        amount,
    } = &event.payload
    {
        ui["giftDetails"] = json!({
            "giftId":id,
            "name":name,
            "count":count,
            "diamonds":0,
            "unit":unit,
            "amount":amount,
            "streakable":false,
        });
    }
    if let LivePayload::Like { count, .. } = &event.payload {
        ui["likeCount"] = json!(count);
        ui["likeViewerKey"] = json!(user.key());
    }
    Some(ui)
}

pub(super) fn automation_envelope(event: &LiveEnvelope, event_id: &str) -> Value {
    let topic = event.payload.event_type();
    let data = automation_data(event);
    let user = event.user.as_ref().map(|user| {
        json!({
            "userId":user.id,
            "uniqueId":user.key(),
            "nickname":user.display_name,
            "avatarUrl":user.avatar_url,
            "secUid":"",
        })
    });
    let mut automation = json!({
        "id":event_id,
        "type":topic,
        "timestamp":event.occurred_at,
        "connectionId":event.connection_id,
        "creator":{
            "uniqueId":identity_key(&event.platform,&event.channel.id),
            "roomId":event.channel.room_id,
        },
        "user":user,
        "data":data,
        "platform":event.platform,
        "sourceEventId":event.source_event_id,
        "extensions":event.extensions,
    });
    if let Some(fields) = automation.as_object_mut() {
        // Host-owned provenance is explicit; plugin-controlled extension
        // data can never overwrite these top-level fields because they are
        // written after deserialization into a fresh envelope.
        fields.insert("platform".into(), json!(event.platform));
    }
    automation
}

pub(super) fn system_envelope(
    session: &PlatformSessionSnapshot,
    payload: LivePayload,
) -> Option<LiveEnvelope> {
    let now = tiktools_live::now_millis();
    Some(LiveEnvelope {
        schema_version: SCHEMA_VERSION,
        platform: session.platform.clone(),
        connection_id: session.connection_id.clone(),
        session_id: session.session_id.clone(),
        channel: session.channel.clone()?,
        source_event_id: None,
        occurred_at: now,
        received_at: now,
        is_history: false,
        user: None,
        payload,
        extensions: Map::new(),
    })
}
