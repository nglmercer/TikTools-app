//! Automation runtime unit tests.
mod provenance;
mod versioned;

use super::http_actions::http_error_reason;
use crate::{AppCore, AutomationEvent, HostEmitter};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::sync::Arc;

struct NoopEmitter;
impl HostEmitter for NoopEmitter {
    fn emit(&self, _: crate::ipc::messages::HostMessage) {}
}

fn automation_counters(core: &AppCore) -> (u64, u64, u64, u64) {
    let state = &core.automation_state;
    (
        state.events_completed.load(Ordering::Relaxed),
        state.actions_ok.load(Ordering::Relaxed),
        state.actions_failed.load(Ordering::Relaxed),
        state.exec_latency_sum_ms.load(Ordering::Relaxed),
    )
}

/// Live execution records completions and distinguishes action success
/// from failure, so saturation (rejected admissions) never masquerades
/// as plugin failure.
#[tokio::test]
async fn automation_execution_records_outcomes() {
    use crate::services::{AwardOptions, PointAction};
    let core = Arc::new(AppCore::new(Arc::new(NoopEmitter)));
    core.points.award_points(
        "metrics-viewer",
        PointAction::Manual,
        AwardOptions {
            custom_amount: Some(10.0),
            ..AwardOptions::default()
        },
    );
    core.automation.replace_snapshot(&json!({
        "actions": [{
            "id": "act", "name": "Subtract", "enabled": true,
            "typeId": "core.points.subtract",
            "config": {"uniqueId": "{{ event.user.uniqueId }}", "amount": 1.0},
        }],
        "events": [{
            "id": "event", "enabled": true, "trigger": "tiktok.chat",
            "filters": [], "actionIds": ["act"],
        }],
    }));
    let event_for =
        |user: &str| json!({"type": "tiktok.chat", "user": {"uniqueId": user}, "data": {}});
    let (completed, ok, failed, _) = automation_counters(&core);
    core.run_automation_event(AutomationEvent::owner(event_for("metrics-viewer")))
        .await;
    let (completed2, ok2, failed2, _) = automation_counters(&core);
    assert_eq!(completed2, completed + 1);
    assert_eq!(ok2, ok + 1);
    assert_eq!(failed2, failed);
    // Unknown viewer: the action fails deterministically, counted apart.
    core.run_automation_event(AutomationEvent::owner(event_for("metrics-ghost")))
        .await;
    let (completed3, ok3, failed3, _) = automation_counters(&core);
    assert_eq!(completed3, completed + 2);
    assert_eq!(ok3, ok + 1);
    assert_eq!(failed3, failed + 1);
}

#[test]
fn fast_decision_lane_records_outcomes_and_health_latency() {
    let core = AppCore::new(Arc::new(NoopEmitter));
    core.automation.replace_snapshot(&json!({
        "actions": [{
            "id": "decide", "name": "Decide", "enabled": true,
            "typeId": "core.decision",
            "config": {"action": "suppress", "targets": "feed", "reason": "bad-term"},
        }],
        "events": [{
            "id": "decision-rule", "enabled": true, "trigger": "tiktok.chat",
            "filters": [{"path": "event.data.comment", "operator": "contains", "value": "bad"}],
            "actionIds": ["decide"],
        }],
    }));
    let bad = json!({
        "type": "tiktok.chat",
        "user": {"uniqueId": "alice"},
        "data": {"comment": "very bad"},
    });
    let decisions = core.evaluate_fast_lane_decision_rules(&bad);
    assert_eq!(decisions.len(), 1);
    assert_eq!(
        decisions[0].action,
        tiktools_plugin_api::DecisionAction::Suppress
    );
    assert_eq!(
        decisions[0].status,
        tiktools_plugin_api::DecisionStatus::Provisional
    );
    assert_eq!(
        core.automation_state
            .decision_fast_evaluated
            .load(Ordering::Relaxed),
        1
    );
    assert_eq!(
        core.automation_state
            .decision_fast_hidden
            .load(Ordering::Relaxed),
        1
    );

    let clean = json!({
        "type": "tiktok.chat",
        "user": {"uniqueId": "alice"},
        "data": {"comment": "hello"},
    });
    assert!(core.evaluate_fast_lane_decision_rules(&clean).is_empty());
    assert_eq!(
        core.automation_state
            .decision_fast_allowed
            .load(Ordering::Relaxed),
        1
    );
    let lane = &core.system_health()["automation"]["fastDecisionLane"];
    assert_eq!(lane["evaluated"], 2);
    assert_eq!(lane["hidden"], 1);
    assert_eq!(lane["allowed"], 1);
    assert_eq!(lane["latency"]["samples"], 2);
    assert!(lane["latency"]["p50Ms"].is_number());
    assert!(lane["latency"]["p95Ms"].is_number());
    assert!(lane["latency"]["p99Ms"].is_number());
}

#[tokio::test]
async fn automation_plane_decision_suppresses_entire_dispatch() {
    use crate::services::{AwardOptions, PointAction};
    let core = Arc::new(AppCore::new(Arc::new(NoopEmitter)));
    core.points.award_points(
        "decision-viewer",
        PointAction::Manual,
        AwardOptions {
            custom_amount: Some(10.0),
            ..AwardOptions::default()
        },
    );
    core.automation.replace_snapshot(&json!({
        "actions": [{
            "id": "penalty", "name": "Penalty", "enabled": true,
            "typeId": "core.points.subtract",
            "config": {"uniqueId": "{{ event.user.uniqueId }}", "amount": 1.0},
        }],
        "events": [{
            "id": "event", "enabled": true, "trigger": "tiktok.chat",
            "filters": [], "actionIds": ["penalty"],
        }],
    }));
    let mut event = json!({
        "type": "tiktok.chat",
        "user": {"uniqueId": "decision-viewer"},
        "data": {"comment": "hello"},
    });
    let decision = tiktools_plugin_api::EventDecision::suppress(
        tiktools_plugin_api::DecisionActor {
            kind: "core-rules".into(),
            id: "test".into(),
        },
        vec![tiktools_plugin_api::DecisionTarget::Automation],
    );
    crate::decision_engine::write_event_decisions(&mut event, &[decision]);
    core.run_automation_event(AutomationEvent::owner(event))
        .await;
    assert_eq!(
        core.points.viewer("decision-viewer").unwrap()["points"],
        json!(10.0)
    );
}

#[tokio::test]
async fn points_target_decision_skips_only_points_effects() {
    use crate::services::{AwardOptions, PointAction};
    let core = Arc::new(AppCore::new(Arc::new(NoopEmitter)));
    core.points.award_points(
        "target-viewer",
        PointAction::Manual,
        AwardOptions {
            custom_amount: Some(10.0),
            ..AwardOptions::default()
        },
    );
    core.automation.replace_snapshot(&json!({
        "actions": [{
            "id": "penalty", "name": "Penalty", "enabled": true,
            "typeId": "core.points.subtract",
            "config": {"uniqueId": "{{ event.user.uniqueId }}", "amount": 1.0},
        }],
        "events": [{
            "id": "event", "enabled": true, "trigger": "tiktok.chat",
            "filters": [], "actionIds": ["penalty"],
        }],
    }));
    let mut event = json!({
        "type": "tiktok.chat",
        "user": {"uniqueId": "target-viewer"},
        "data": {"comment": "hello"},
    });
    let decision = tiktools_plugin_api::EventDecision::suppress(
        tiktools_plugin_api::DecisionActor {
            kind: "core-rules".into(),
            id: "test".into(),
        },
        vec![tiktools_plugin_api::DecisionTarget::Points],
    );
    crate::decision_engine::write_event_decisions(&mut event, &[decision]);
    core.run_automation_event(AutomationEvent::owner(event))
        .await;
    assert_eq!(
        core.points.viewer("target-viewer").unwrap()["points"],
        json!(10.0)
    );
}

#[test]
fn error_reasons_prefer_server_messages_then_snippets() {
    // SonicBoom-style JSON error envelope.
    assert_eq!(
        http_error_reason(
            &json!({"error": "bad_request", "message": "voice must be a valid voice name"})
        )
        .as_deref(),
        Some("voice must be a valid voice name")
    );
    // Code-only envelope falls back to the code.
    assert_eq!(
        http_error_reason(&json!({"error": "bad_request"})).as_deref(),
        Some("bad_request")
    );
    // Plain-text bodies collapse whitespace and truncate.
    assert_eq!(
        http_error_reason(&Value::String("  failed\nbadly  ".to_owned())).as_deref(),
        Some("failed badly")
    );
    let long = "x".repeat(500);
    let reason = http_error_reason(&Value::String(long)).unwrap();
    assert_eq!(reason.chars().count(), 301);
    assert!(reason.ends_with('…'));
    // Empty or scalar bodies keep the legacy bare status text.
    assert_eq!(http_error_reason(&Value::String("   ".to_owned())), None);
    assert_eq!(http_error_reason(&Value::Null), None);
    assert_eq!(http_error_reason(&json!(500)), None);
}
