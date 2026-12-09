//! Ingestion pipeline: batch and message handling on the application core.

use super::project::{automation_envelope, system_envelope, ui_event};
use super::validate::{
    valid_capabilities, valid_stream, validate_channel, validate_error, validate_event_input,
};
use super::PlatformSession;
use crate::services::{AwardOptions, PointAction};
use crate::{events, recover_mutex, AppCore, AutomationEvent};
use serde_json::{json, Map, Value};
use std::sync::Arc;
use tiktools_live::{
    identity_key, ChannelIdentity, LiveEnvelope, LiveEventInput, LiveIngestBatch, LivePayload,
    PlatformIngestMessage, PlatformSessionSnapshot, SessionState, ViewerIdentity,
    MAX_BATCH_MESSAGES, SCHEMA_VERSION,
};

const MAX_SESSIONS_PER_PLUGIN: usize = 32;
const MAX_SESSIONS_TOTAL: usize = 128;

// The constant lives in plugin-api, not in the provider-neutral contract crate.
const LIVE_INGEST_CAPABILITY: &str = tiktools_plugin_api::capabilities::LIVE_INGEST;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct LiveIngestOutcome {
    pub(crate) accepted: usize,
    pub(crate) duplicates: usize,
    pub(crate) rejected: usize,
}

fn dispatch_provider_disconnect(owner: &Arc<AppCore>, event: AutomationEvent) {
    if tokio::runtime::Handle::try_current().is_ok() {
        owner.queue_automation_event(event);
        return;
    }
    // Control-plane mutations are synchronous APIs and some embedders invoke
    // them outside a Tokio context. Keep disconnect semantics intact there
    // without panicking in `tokio::spawn`; this fallback is cold-path only.
    let owner = Arc::clone(owner);
    std::thread::spawn(move || {
        let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        else {
            return;
        };
        runtime.block_on(owner.publish_automation_event(event));
    });
}

impl AppCore {
    pub(crate) async fn ingest_live_platform_batch(
        self: &Arc<Self>,
        plugin_id: &str,
        data: Value,
    ) -> Result<LiveIngestOutcome, String> {
        self.live_platforms.set_owner(self);
        let Some(plugin) = self.plugins.get(plugin_id) else {
            return Err("plugin is not in the host catalog".into());
        };
        self.capabilities
            .require_capability(&plugin.manifest, LIVE_INGEST_CAPABILITY)
            .map_err(|error| error.to_string())?;
        let batch: LiveIngestBatch = serde_json::from_value(data)
            .map_err(|error| format!("invalid live ingest batch: {error}"))?;
        if batch.schema_version != SCHEMA_VERSION {
            return Err("unsupported live ingest schema version".into());
        }
        if batch.messages.is_empty() || batch.messages.len() > MAX_BATCH_MESSAGES {
            return Err("invalid live ingest batch size".into());
        }
        let mut outcome = LiveIngestOutcome::default();
        for message in batch.messages {
            match self.ingest_live_platform_message(plugin_id, message).await {
                Ok(true) => outcome.accepted += 1,
                Ok(false) => outcome.duplicates += 1,
                Err(error) => {
                    outcome.rejected += 1;
                    tracing::warn!(plugin = %plugin_id, %error, "live platform ingest message rejected");
                }
            }
        }
        Ok(outcome)
    }

    async fn ingest_live_platform_message(
        self: &Arc<Self>,
        plugin_id: &str,
        message: PlatformIngestMessage,
    ) -> Result<bool, String> {
        match message {
            PlatformIngestMessage::SessionStart {
                stream,
                channel,
                capabilities,
            } => {
                if !valid_stream(&stream) {
                    return Err("invalid stream key".into());
                }
                validate_channel(&channel)?;
                let now = tiktools_live::now_millis();
                let snapshot = {
                    let mut sessions =
                        recover_mutex(&self.live_platforms.sessions, "live platform sessions");
                    let plugin_count = sessions
                        .keys()
                        .filter(|(plugin, _)| plugin == plugin_id)
                        .count();
                    let key = (plugin_id.to_owned(), stream.clone());
                    if !sessions.contains_key(&key)
                        && (sessions.len() >= MAX_SESSIONS_TOTAL
                            || plugin_count >= MAX_SESSIONS_PER_PLUGIN)
                    {
                        return Err("platform session capacity reached".into());
                    }
                    let room_id = if channel.room_id.is_empty() {
                        channel.id.clone()
                    } else {
                        channel.room_id
                    };
                    let channel = ChannelIdentity {
                        platform: plugin_id.to_owned(),
                        id: channel.id,
                        handle: channel.handle,
                        room_id,
                    };
                    let entry = sessions.entry(key).or_insert_with(|| {
                        let sequence = self.next_sequence();
                        PlatformSession {
                            snapshot: PlatformSessionSnapshot {
                                session_id: format!("platform-session-{sequence}"),
                                connection_id: format!("platform-connection-{sequence}"),
                                platform: plugin_id.to_owned(),
                                stream: stream.clone(),
                                state: SessionState::Connecting,
                                channel: None,
                                capabilities: capabilities.clone(),
                                reconnect_attempt: 0,
                                retry_after_ms: None,
                                error: None,
                                started_at: now,
                                updated_at: now,
                            },
                            ended: false,
                        }
                    });
                    entry.ended = false;
                    entry.snapshot.channel = Some(channel);
                    entry.snapshot.capabilities = capabilities;
                    entry.snapshot.state = SessionState::Connected;
                    entry.snapshot.error = None;
                    entry.snapshot.retry_after_ms = None;
                    entry.snapshot.updated_at = now;
                    entry.snapshot.clone()
                };
                self.events
                    .publish_domain(events::DomainEvent::LivePlatformSession {
                        session: snapshot.clone(),
                    });
                if let Some(input) = system_event_input(LivePayload::Connected) {
                    self.ingest_session_event(plugin_id, &snapshot.stream, input)
                        .await?;
                }
                Ok(true)
            }
            PlatformIngestMessage::SessionState {
                stream,
                state,
                reconnect_attempt,
                retry_after_ms,
                error,
            } => {
                if !valid_stream(&stream) {
                    return Err("invalid stream key".into());
                }
                if let Some(error) = &error {
                    validate_error(error)?;
                }
                let snapshot = {
                    let mut sessions =
                        recover_mutex(&self.live_platforms.sessions, "live platform sessions");
                    let session = sessions
                        .get_mut(&(plugin_id.to_owned(), stream.clone()))
                        .ok_or_else(|| "platform session does not exist".to_owned())?;
                    session.snapshot.state = state;
                    session.snapshot.reconnect_attempt = reconnect_attempt;
                    session.snapshot.retry_after_ms = retry_after_ms.filter(|ms| *ms <= 3_600_000);
                    session.snapshot.error = error;
                    session.snapshot.updated_at = tiktools_live::now_millis();
                    session.snapshot.clone()
                };
                self.events
                    .publish_domain(events::DomainEvent::LivePlatformSession { session: snapshot });
                Ok(true)
            }
            PlatformIngestMessage::SessionEnd { stream, error } => {
                if !valid_stream(&stream) {
                    return Err("invalid stream key".into());
                }
                if let Some(error) = &error {
                    validate_error(error)?;
                }
                let snapshot = {
                    let mut sessions =
                        recover_mutex(&self.live_platforms.sessions, "live platform sessions");
                    let session = sessions
                        .get_mut(&(plugin_id.to_owned(), stream.clone()))
                        .ok_or_else(|| "platform session does not exist".to_owned())?;
                    session.ended = true;
                    session.snapshot.state = if error.is_some() {
                        SessionState::Error
                    } else {
                        SessionState::Disconnected
                    };
                    session.snapshot.error = error;
                    session.snapshot.updated_at = tiktools_live::now_millis();
                    session.snapshot.clone()
                };
                if let Some(input) = system_event_input(LivePayload::Disconnected) {
                    let _ = self.ingest_session_event(plugin_id, &stream, input).await;
                }
                self.events
                    .publish_domain(events::DomainEvent::LivePlatformSession { session: snapshot });
                recover_mutex(&self.live_platforms.sessions, "live platform sessions")
                    .remove(&(plugin_id.to_owned(), stream));
                Ok(true)
            }
            PlatformIngestMessage::Gap { stream, lost } => {
                if !valid_stream(&stream) || lost == 0 || lost > 1_000_000 {
                    return Err("invalid platform gap".into());
                }
                let connection_id = {
                    let sessions =
                        recover_mutex(&self.live_platforms.sessions, "live platform sessions");
                    sessions
                        .get(&(plugin_id.to_owned(), stream))
                        .ok_or_else(|| "platform session does not exist".to_owned())?
                        .snapshot
                        .connection_id
                        .clone()
                };
                self.events
                    .publish_domain(events::DomainEvent::LivePlatformGap {
                        connection_id,
                        lost,
                    });
                Ok(true)
            }
            PlatformIngestMessage::Event { stream, event } => {
                if !valid_stream(&stream) {
                    return Err("invalid stream key".into());
                }
                self.ingest_session_event(plugin_id, &stream, *event).await
            }
        }
    }

    async fn ingest_session_event(
        self: &Arc<Self>,
        plugin_id: &str,
        stream: &str,
        input: LiveEventInput,
    ) -> Result<bool, String> {
        validate_event_input(&input)?;
        let session = {
            let sessions = recover_mutex(&self.live_platforms.sessions, "live platform sessions");
            sessions
                .get(&(plugin_id.to_owned(), stream.to_owned()))
                .filter(|session| {
                    !session.ended || matches!(input.payload, LivePayload::Disconnected)
                })
                .map(|session| session.snapshot.clone())
        }
        .ok_or_else(|| "platform session does not exist".to_owned())?;
        if session.state != SessionState::Connected
            && !matches!(
                input.payload,
                LivePayload::Connected | LivePayload::Disconnected
            )
        {
            return Err("platform session is not connected".into());
        }
        if !valid_capabilities(&input.payload, &session.capabilities) {
            return Err("platform capability was not declared by the session".into());
        }
        let channel = session
            .channel
            .clone()
            .ok_or_else(|| "platform session has no verified channel".to_owned())?;
        let received_at = tiktools_live::now_millis();
        let envelope = LiveEnvelope {
            schema_version: SCHEMA_VERSION,
            platform: plugin_id.to_owned(),
            connection_id: session.connection_id.clone(),
            session_id: session.session_id.clone(),
            channel,
            source_event_id: input.source_event_id,
            occurred_at: input.occurred_at.unwrap_or(received_at).min(received_at),
            received_at,
            is_history: input.is_history,
            user: input.user.map(|user| {
                let display_name = if user.display_name.is_empty() {
                    user.handle.clone()
                } else {
                    user.display_name
                };
                ViewerIdentity {
                    platform: plugin_id.to_owned(),
                    id: user.id,
                    handle: user.handle,
                    display_name,
                    avatar_url: user.avatar_url,
                }
            }),
            payload: input.payload,
            extensions: input.extensions,
        };
        if self.live_platforms.duplicate(&envelope) {
            return Ok(false);
        }
        self.handle_live_platform_event(envelope).await?;
        Ok(true)
    }

    async fn handle_live_platform_event(
        self: &Arc<Self>,
        event: LiveEnvelope,
    ) -> Result<(), String> {
        self.events
            .publish_domain(events::DomainEvent::LivePlatformEvent {
                event: Box::new(event.clone()),
            });
        let topic = event.payload.event_type();
        let event_id = format!("platform-{}-{}", event.connection_id, self.next_sequence());
        let mut automation = automation_envelope(&event, &event_id);
        // The same host-owned fast decision lane covers platform producers:
        // raw-field rules run before feed presentation, while evidence rules
        // are evaluated again after asynchronous enrichment.
        if matches!(
            automation.get("type").and_then(Value::as_str),
            Some("live.chat" | "tiktok.chat")
        ) {
            let decisions = self.evaluate_fast_lane_decision_rules(&automation);
            crate::decision_engine::write_event_decisions(&mut automation, &decisions);
        }
        let admission_decisions = crate::decision_engine::read_event_decisions(&automation);
        if event.is_history {
            let mut raw_event = automation;
            crate::decision_engine::strip_host_intel(&mut raw_event);
            self.events.publish_domain(events::DomainEvent::LiveEvent {
                event_type: topic.into(),
                event: raw_event,
            });
        } else {
            self.queue_automation_event(AutomationEvent::owner_without_delegation(automation));
        }
        if let Some(mut ui) = ui_event(&event, &event_id) {
            let creator = identity_key(&event.platform, &event.channel.id);
            let suppress_feed = admission_decisions
                .iter()
                .any(|decision| decision.blocks_target(tiktools_plugin_api::DecisionTarget::Feed));
            if admission_decisions
                .iter()
                .any(|decision| decision.redacts_target(tiktools_plugin_api::DecisionTarget::Feed))
                && ui["kind"] == "chat"
            {
                ui["text"] = json!("");
                ui["i18nParams"]["comment"] = json!("");
                ui["moderation"] = json!({
                    "action": "redact",
                    "reasons": admission_decisions
                        .iter()
                        .find(|decision| decision.redacts_target(tiktools_plugin_api::DecisionTarget::Feed))
                        .map(|decision| decision.reasons.clone())
                        .unwrap_or_default(),
                });
            }
            if !suppress_feed {
                self.events
                    .publish_live_event_from_creator(ui, Some(&creator));
            }
        }
        if event.is_history {
            return Ok(());
        }
        #[cfg(feature = "persistence")]
        {
            let db = self.db.clone();
            let record = event.clone();
            let recorded =
                tokio::task::spawn_blocking(move || db.record_platform_activity(&record))
                    .await
                    .map_err(|_| "platform analytics task failed".to_owned())?;
            if recorded.is_err() {
                self.events
                    .publish_domain(events::DomainEvent::LivePlatformGap {
                        connection_id: event.connection_id.clone(),
                        lost: 1,
                    });
                return Err("platform analytics persistence failed".into());
            }
        }
        let suppress_points = admission_decisions
            .iter()
            .any(|decision| decision.blocks_target(tiktools_plugin_api::DecisionTarget::Points));
        if suppress_points {
            return Ok(());
        }
        let Some(user) = event.user else {
            return Ok(());
        };
        let action = match event.payload {
            LivePayload::Chat { .. } => PointAction::Chat,
            LivePayload::Follow => PointAction::Follow,
            LivePayload::Like { .. } => PointAction::Like,
            LivePayload::Share { .. } => PointAction::Share,
            LivePayload::Join => PointAction::Join,
            _ => return Ok(()),
        };
        let count = match event.payload {
            LivePayload::Like { count, .. } | LivePayload::Share { count } => Some(count as f64),
            _ => None,
        };
        let key = user.key();
        let options = AwardOptions {
            user_id: Some(user.id.clone()),
            nickname: Some(user.display_name.clone()),
            avatar_url: user.avatar_url.clone(),
            count,
            ..Default::default()
        };
        let points = self.points.clone();
        match tokio::task::spawn_blocking(move || points.award_points(&key, action, options)).await
        {
            Ok(Some(award)) => {
                if award.delta != 0.0 {
                    let data =
                        serde_json::to_value(crate::contracts::PointsAwardedAutomationData {
                            unique_id: award.unique_id.clone(),
                            delta: award.delta,
                            total_points: award.total_points,
                            level: award.level,
                            currency_name: award.currency_name.clone(),
                            reason: topic.trim_start_matches("live.").into(),
                        })
                        .expect("points awarded data");
                    self.queue_automation_event(AutomationEvent::owner_without_delegation(json!({
                        "id":format!("points-awarded-{event_id}"),
                        "type":"points.awarded",
                        "platform":event.platform,
                        "timestamp":tiktools_live::now_millis(),
                        "connectionId":event.connection_id,
                        "creator":{"uniqueId":identity_key(&event.platform,&event.channel.id),"roomId":event.channel.room_id},
                        "data":data,
                    })));
                }
                self.events
                    .publish_domain(events::DomainEvent::PointsChanged {
                        unique_id: award.unique_id,
                        delta: award.delta,
                        total_points: award.total_points,
                        level: award.level,
                    });
                self.emit_leaderboard_if_due();
            }
            Ok(None) => {}
            Err(_) => {
                self.events
                    .publish_domain(events::DomainEvent::LivePlatformGap {
                        connection_id: event.connection_id,
                        lost: 1,
                    });
            }
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn live_platform_sessions(&self) -> Vec<PlatformSessionSnapshot> {
        recover_mutex(&self.live_platforms.sessions, "live platform sessions")
            .values()
            .filter(|session| !session.ended)
            .map(|session| session.snapshot.clone())
            .collect()
    }

    pub(crate) fn end_live_platform_plugin_sessions(&self, plugin_id: &str) {
        for session in self.live_platforms.end_plugin_sessions(plugin_id) {
            let disconnected = system_envelope(&session, LivePayload::Disconnected);
            self.events
                .publish_domain(events::DomainEvent::LivePlatformSession { session });
            let Some(event) = disconnected else {
                continue;
            };
            self.events
                .publish_domain(events::DomainEvent::LivePlatformEvent {
                    event: Box::new(event.clone()),
                });
            let event_id = format!("platform-{}-{}", event.connection_id, self.next_sequence());
            if let Some(owner) = self.live_platforms.owner() {
                dispatch_provider_disconnect(
                    &owner,
                    AutomationEvent::owner_without_delegation(automation_envelope(
                        &event, &event_id,
                    )),
                );
            }
            #[cfg(feature = "persistence")]
            if self.db.record_platform_activity(&event).is_err() {
                self.events
                    .publish_domain(events::DomainEvent::LivePlatformGap {
                        connection_id: event.connection_id,
                        lost: 1,
                    });
            }
        }
    }
}

fn system_event_input(payload: LivePayload) -> Option<LiveEventInput> {
    Some(LiveEventInput {
        source_event_id: None,
        occurred_at: None,
        is_history: false,
        user: None,
        payload,
        extensions: Map::new(),
    })
}
