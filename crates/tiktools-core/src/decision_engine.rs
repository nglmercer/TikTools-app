//! Host-owned decision evaluation and enforcement helpers.
//!
//! Manual decision rules reuse ordinary automation filters, but their action
//! is the non-executable control-plane type `core.decision`. That keeps rule
//! authoring, dry-run and future agent management inside the existing
//! automation library while ensuring the host remains the enforcement boundary.

use serde_json::{Map, Value};
use std::sync::atomic::Ordering;
use std::time::Duration;
use tiktools_plugin_api::{
    DecisionAction, DecisionActor, DecisionPolicyRef, DecisionStatus, DecisionTarget, EventDecision,
};

use crate::AppCore;

/// Built-in control-plane action type used by manual decision rules.
pub(crate) const CORE_DECISION_ACTION_TYPE: &str = "core.decision";
/// Defensive cap for decision arrays read from untrusted JSON. Host-reduced
/// operative sets are bounded by the target count; the larger read cap keeps
/// diagnostics tolerant without letting a forged payload allocate unbounded
/// decision objects.
const MAX_READ_DECISIONS: usize = 16;
/// Recent latency window exposed as percentiles in system health.
pub(crate) const FAST_DECISION_LATENCY_SAMPLES: usize = 1024;
/// Every enforcement target in stable evaluation order.
type DecisionRank = (u8, u8, u8);
type TargetWinner = (usize, DecisionRank);

impl AppCore {
    /// Evaluates manual `core.decision` rules against the current event. The
    /// same rules can run in the fast raw-chat lane (`provisional`) and again
    /// after evidence enrichment (`final`). Every valid matching decision is
    /// returned in deterministic automation index order; host reduction is
    /// target-aware, so a feed-only rule never erase an unrelated TTS rule.
    pub(crate) fn evaluate_core_decision_rules(
        &self,
        event: &Value,
        status: DecisionStatus,
    ) -> Vec<EventDecision> {
        let mut decisions = Vec::new();
        let mut malformed = false;
        for record in self.automation.matching_decision_records(event) {
            if status == DecisionStatus::Provisional
                && record_uses_evidence_paths(&record.definition)
            {
                continue;
            }
            let record_id = record
                .definition
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("decision-rule")
                .to_owned();
            for action in &record.actions {
                if action.definition.get("typeId").and_then(Value::as_str)
                    != Some(CORE_DECISION_ACTION_TYPE)
                {
                    continue;
                }
                match decision_from_core_action(&action.definition, &record_id, status) {
                    Some(decision) => decisions.push(decision),
                    None => malformed = true,
                }
            }
        }
        // A malformed control action is not a clean evaluation. It never
        // suppresses the event by itself, but the fast-lane health counters
        // must show that part of the configured decision surface did not run.
        if malformed && status == DecisionStatus::Provisional {
            self.automation_state
                .decision_fast_degraded
                .fetch_add(1, Ordering::Relaxed);
        }
        decisions
    }

    /// Runs the synchronous pre-publication lane and records its aggregate
    /// cost/outcome. Both native TikTok admission and platform ingestion use
    /// this exact entry point so their enforcement and telemetry cannot drift.
    pub(crate) fn evaluate_fast_lane_decision_rules(&self, event: &Value) -> Vec<EventDecision> {
        let started = std::time::Instant::now();
        let decisions = self.evaluate_core_decision_rules(event, DecisionStatus::Provisional);
        self.record_fast_decision_metrics(&decisions, started.elapsed());
        decisions
    }

    fn record_fast_decision_metrics(&self, decisions: &[EventDecision], elapsed: Duration) {
        let state = &self.automation_state;
        state
            .decision_fast_evaluated
            .fetch_add(1, Ordering::Relaxed);
        if decisions
            .iter()
            .any(|decision| decision.blocks_target(DecisionTarget::Feed))
        {
            state.decision_fast_hidden.fetch_add(1, Ordering::Relaxed);
        } else if decisions
            .iter()
            .any(|decision| decision.redacts_target(DecisionTarget::Feed))
        {
            state.decision_fast_redacted.fetch_add(1, Ordering::Relaxed);
        } else {
            state.decision_fast_allowed.fetch_add(1, Ordering::Relaxed);
        }
        if decisions.iter().any(|decision| {
            !matches!(
                decision.status,
                DecisionStatus::Final | DecisionStatus::Provisional
            )
        }) {
            state.decision_fast_degraded.fetch_add(1, Ordering::Relaxed);
        }
        let micros = elapsed.as_micros().min(u64::MAX as u128) as u64;
        let mut samples = crate::recover_mutex(
            &state.decision_fast_latency_micros,
            "fast decision latency samples",
        );
        if samples.len() >= FAST_DECISION_LATENCY_SAMPLES {
            samples.pop_front();
        }
        samples.push_back(micros);
    }
}

/// Whether a rule references evidence that cannot exist in the synchronous
/// pre-publication lane. Negative operators treat missing values as empty in
/// the filter language, so merely evaluating these rules early would make
/// evidence-dependent `neq`/`is-false` predicates pass before evidence exists.
fn record_uses_evidence_paths(record: &Value) -> bool {
    fn filter_uses_evidence(filter: &Value) -> bool {
        filter
            .get("path")
            .and_then(Value::as_str)
            .is_some_and(|path| {
                let path = path.strip_prefix("event.").unwrap_or(path);
                path == "intel" || path.starts_with("intel.")
            })
    }
    record
        .get("filters")
        .and_then(Value::as_array)
        .is_some_and(|filters| filters.iter().any(filter_uses_evidence))
        || record
            .get("anyOf")
            .and_then(Value::as_array)
            .is_some_and(|groups| {
                groups.iter().any(|group| {
                    group
                        .as_array()
                        .is_some_and(|filters| filters.iter().any(filter_uses_evidence))
                })
            })
}

/// Typed configuration of one manual `core.decision` action. This is the
/// single grammar shared by runtime evaluation and draft classification; the
/// closed action/target enums remain the source of truth for valid values.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CoreDecisionConfig {
    pub action: DecisionAction,
    pub targets: Vec<DecisionTarget>,
    pub confidence: Option<f64>,
    pub reasons: Vec<String>,
    pub evidence_refs: Vec<String>,
}

/// Parses user-editable decision configuration without silently widening or
/// dropping malformed input. Missing/null fields use safe runtime defaults;
/// present but malformed fields invalidate the whole control action.
pub(crate) fn parse_core_decision_config(config: Option<&Value>) -> Option<CoreDecisionConfig> {
    match config {
        None | Some(Value::Null) => parse_core_decision_object(None),
        Some(Value::Object(object)) => parse_core_decision_object(Some(object)),
        Some(_) => None,
    }
}

fn parse_core_decision_object(object: Option<&Map<String, Value>>) -> Option<CoreDecisionConfig> {
    let get = |key: &str| object.and_then(|object| object.get(key));
    let action = match get("action") {
        None | Some(Value::Null) => DecisionAction::Suppress,
        Some(Value::String(action)) => {
            serde_json::from_value(Value::String(action.trim().to_owned())).ok()?
        }
        Some(_) => return None,
    };
    let targets = parse_targets(get("targets"))?;
    let confidence = match get("confidence") {
        None | Some(Value::Null) => None,
        Some(Value::Number(_)) => {
            let confidence = get("confidence").and_then(Value::as_f64)?;
            if !confidence.is_finite() || !(0.0..=1.0).contains(&confidence) {
                return None;
            }
            Some(confidence)
        }
        Some(Value::String(value)) => {
            let confidence = value.trim().parse::<f64>().ok()?;
            if !confidence.is_finite() || !(0.0..=1.0).contains(&confidence) {
                return None;
            }
            Some(confidence)
        }
        Some(_) => return None,
    };
    let mut reasons = parse_string_list(get("reasons"), true)?;
    for reason in parse_string_list(get("reason"), false)? {
        if !reasons.contains(&reason) {
            reasons.push(reason);
        }
    }
    let reasons = bounded_strings(
        reasons,
        tiktools_plugin_api::decision::MAX_DECISION_REASONS,
        tiktools_plugin_api::decision::MAX_DECISION_REASON_CHARS,
    )?;
    let evidence_refs = bounded_strings(
        parse_string_list(get("evidenceRefs"), true)?,
        tiktools_plugin_api::decision::MAX_DECISION_EVIDENCE_REFS,
        tiktools_plugin_api::decision::MAX_DECISION_EVIDENCE_REF_CHARS,
    )?;
    Some(CoreDecisionConfig {
        action,
        targets,
        confidence,
        reasons,
        evidence_refs,
    })
}

/// Converts one matched `core.decision` action into the typed neutral
/// decision contract. Malformed control actions are ignored; they never act
/// as clean evidence and never execute as plugin actions.
fn decision_from_core_action(
    action: &Value,
    record_id: &str,
    status: DecisionStatus,
) -> Option<EventDecision> {
    if action.get("typeId").and_then(Value::as_str) != Some(CORE_DECISION_ACTION_TYPE) {
        return None;
    }
    let parsed = parse_core_decision_config(action.get("config"))?;
    let action_id = action
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.trim().is_empty())
        .unwrap_or(record_id)
        .to_owned();
    let decision = EventDecision {
        schema_version: tiktools_plugin_api::EVENT_DECISION_SCHEMA_VERSION,
        status,
        action: parsed.action,
        targets: parsed.targets,
        confidence: parsed.confidence,
        reasons: parsed.reasons,
        evidence_refs: parsed.evidence_refs,
        policy: Some(DecisionPolicyRef {
            id: record_id.to_owned(),
            revision: None,
        }),
        decider: DecisionActor {
            kind: "core-rules".to_owned(),
            id: action_id,
        },
    };
    decision.validate().ok()?;
    Some(decision)
}

fn parse_targets(value: Option<&Value>) -> Option<Vec<DecisionTarget>> {
    let targets = match value {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::String(value)) => {
            let value = value.trim();
            if value.is_empty() {
                Vec::new()
            } else {
                let parts: Vec<_> = value.split(',').map(str::trim).collect();
                if parts.iter().any(|part| part.is_empty()) {
                    return None;
                }
                parts.into_iter().map(str::to_owned).collect()
            }
        }
        Some(Value::Array(values)) => {
            let mut targets = Vec::with_capacity(values.len());
            for entry in values {
                let entry = entry.as_str()?;
                let entry = entry.trim();
                if entry.is_empty() {
                    return None;
                }
                targets.push(entry.to_owned());
            }
            targets
        }
        Some(_) => return None,
    };
    let mut parsed = Vec::with_capacity(targets.len());
    let mut seen = std::collections::BTreeSet::new();
    for target in targets {
        let target: DecisionTarget = serde_json::from_value(Value::String(target)).ok()?;
        if !seen.insert(target) {
            return None;
        }
        parsed.push(target);
    }
    Some(parsed)
}

fn parse_string_list(value: Option<&Value>, split_commas: bool) -> Option<Vec<String>> {
    match value {
        None | Some(Value::Null) => Some(Vec::new()),
        Some(Value::String(value)) => {
            let value = value.trim();
            if value.is_empty() {
                return Some(Vec::new());
            }
            if !split_commas {
                return Some(vec![value.to_owned()]);
            }
            let parts: Vec<_> = value.split(',').map(str::trim).collect();
            if parts.iter().any(|part| part.is_empty()) {
                return None;
            }
            Some(parts.into_iter().map(str::to_owned).collect())
        }
        Some(Value::Array(values)) => {
            let mut parsed = Vec::with_capacity(values.len());
            for entry in values {
                let entry = entry.as_str()?;
                let entry = entry.trim();
                if entry.is_empty() {
                    return None;
                }
                parsed.push(entry.to_owned());
            }
            Some(parsed)
        }
        Some(_) => None,
    }
}

fn bounded_strings(
    values: Vec<String>,
    max_entries: usize,
    max_chars: usize,
) -> Option<Vec<String>> {
    if values.len() > max_entries || values.iter().any(|value| value.chars().count() > max_chars) {
        return None;
    }
    Some(values)
}
/// Reads host-written operative decisions from `event.intel.decisions`.
/// Values are already host-reduced; malformed or excess entries are ignored
/// rather than treated as clean evidence.
pub(crate) fn read_event_decisions(event: &Value) -> Vec<EventDecision> {
    let Some(values) = event.pointer("/intel/decisions").and_then(Value::as_array) else {
        return Vec::new();
    };
    values
        .iter()
        .take(MAX_READ_DECISIONS)
        .filter_map(|value| tiktools_plugin_api::canonical_event_decision(value).ok())
        .collect()
}

/// Writes the target-aware reduced operative decision set. An empty set
/// removes the key rather than serializing a meaningless empty array.
pub(crate) fn write_event_decisions(event: &mut Value, decisions: &[EventDecision]) {
    if !event.is_object() {
        return;
    }
    let reduced = reduce_event_decisions(decisions.to_vec());
    if reduced.is_empty() {
        if let Some(intel) = event.get_mut("intel").and_then(Value::as_object_mut) {
            intel.remove("decisions");
        }
        return;
    }
    if event.get("intel").is_none_or(|value| !value.is_object()) {
        event["intel"] = Value::Object(Default::default());
    }
    event["intel"]["decisions"] = serde_json::to_value(reduced).unwrap_or(Value::Array(Vec::new()));
}

/// Adds decisions to the current host-owned set and writes the reduced result.
/// Sequential decision middleware uses this after every processor so the next
/// decider observes the same operative state the host will enforce.
pub(crate) fn extend_event_decisions(
    event: &mut Value,
    additional: impl IntoIterator<Item = EventDecision>,
) {
    let mut decisions = read_event_decisions(event);
    decisions.extend(
        additional
            .into_iter()
            .filter(|decision| decision.validate().is_ok()),
    );
    write_event_decisions(event, &decisions);
}

/// Removes the complete host-reserved intel namespace before evidence
/// evaluation. Admission decisions are carried separately and re-applied by
/// the host; inbound payloads must never be able to forge evidence, provider
/// output, processing state, or prior decisions.
pub(crate) fn strip_host_intel(event: &mut Value) {
    if let Some(object) = event.as_object_mut() {
        object.remove("intel");
    }
}

/// Stamps a plugin-produced decision with the host-verified actor identity.
/// Plugin-controlled decider fields are never trusted for audit or conflict
/// resolution.
pub(crate) fn stamp_processor_decision(
    mut decision: EventDecision,
    plugin_id: &str,
    processor_id: &str,
) -> Option<EventDecision> {
    decision.decider = DecisionActor {
        kind: "processor".to_owned(),
        id: format!("{plugin_id}/{processor_id}"),
    };
    decision.validate().ok()?;
    Some(decision)
}

fn status_rank(status: DecisionStatus) -> u8 {
    match status {
        DecisionStatus::Final => 3,
        DecisionStatus::Provisional => 2,
        DecisionStatus::Degraded => 1,
        DecisionStatus::Unknown | DecisionStatus::NotEvaluated => 0,
    }
}

/// Lexicographic ordering used per target: authority first, then enforcement
/// severity inside that authority layer, then finality. Higher authority
/// allows an explicit manual `allow` to override a plugin suppression for the
/// same target without letting it erase unrelated target-specific decisions.
fn decision_rank(decision: &EventDecision) -> (u8, u8, u8) {
    if !matches!(
        decision.status,
        DecisionStatus::Final | DecisionStatus::Provisional
    ) {
        return (0, status_rank(decision.status), 0);
    }
    let authority = match (decision.decider.kind.as_str(), decision.status) {
        ("core-rules", DecisionStatus::Final) => 60,
        ("processor", DecisionStatus::Final) => 50,
        (_, DecisionStatus::Final) => 40,
        ("processor", DecisionStatus::Provisional) => 30,
        ("core-rules", DecisionStatus::Provisional) => 10,
        (_, DecisionStatus::Provisional) => 20,
        _ => 0,
    };
    (
        authority,
        decision.action.severity(),
        status_rank(decision.status),
    )
}

/// Reduces proposals into at most one operative decision per target while
/// preserving independent target planes. The returned decisions have their
/// target lists narrowed to the targets they actually win; therefore readers
/// can enforce each decision directly without replaying the conflict graph.
pub(crate) fn reduce_event_decisions(decisions: Vec<EventDecision>) -> Vec<EventDecision> {
    let decisions: Vec<EventDecision> = decisions
        .into_iter()
        .filter(|decision| decision.validate().is_ok())
        .collect();
    let mut winners: [Option<TargetWinner>; DecisionTarget::ALL.len()] =
        [None; DecisionTarget::ALL.len()];
    for (index, decision) in decisions.iter().enumerate() {
        let rank = decision_rank(decision);
        for (slot, target) in DecisionTarget::ALL.iter().enumerate() {
            if !decision.covers_target(*target) {
                continue;
            }
            let replace = winners[slot].is_none_or(|(_, best_rank)| rank > best_rank);
            if replace {
                winners[slot] = Some((index, rank));
            }
        }
    }

    let mut order = Vec::new();
    let mut won_targets: std::collections::BTreeMap<usize, Vec<DecisionTarget>> =
        std::collections::BTreeMap::new();
    for (slot, target) in DecisionTarget::ALL.iter().enumerate() {
        let Some((index, _)) = winners[slot] else {
            continue;
        };
        if !won_targets.contains_key(&index) {
            order.push(index);
        }
        won_targets.entry(index).or_default().push(*target);
    }

    order
        .into_iter()
        .filter_map(|index| {
            let targets = won_targets.get(&index)?.clone();
            let mut decision = decisions[index].clone();
            // Empty means every target. Preserve that compact form only when
            // the decision truly won every target; otherwise narrow the host
            // projection so it cannot over-enforce planes another decision won.
            if !decision.targets.is_empty() || targets.len() != DecisionTarget::ALL.len() {
                decision.targets = targets;
            }
            decision.validate().ok()?;
            Some(decision)
        })
        .collect()
}

/// Explicit degraded decision used when evidence processors failed and no
/// operative rule/decider evaluated the event. `Allow` is not clean here:
/// the `degraded` status prevents enforcement and records that the evaluation
/// state is unknown rather than silently absent.
pub(crate) fn degraded_decision() -> EventDecision {
    let mut decision = EventDecision::allow(DecisionActor {
        kind: "core".to_owned(),
        id: "decision-pipeline".to_owned(),
    });
    decision.status = DecisionStatus::Degraded;
    decision
        .reasons
        .push("evidence-processing-degraded".to_owned());
    decision
}

/// Action types whose primary effect is speech synthesis. Control actions
/// and audio playback are deliberately outside this closed inventory.
pub(crate) fn is_tts_speak_action(type_id: &str) -> bool {
    matches!(type_id, "tts.speak" | "sonicboom.server.speak")
}

/// Whether the operative decisions suppress or drop one enforcement target.
pub(crate) fn decision_blocks_target(event: &Value, target: DecisionTarget) -> bool {
    read_event_decisions(event)
        .iter()
        .any(|decision| decision.blocks_target(target))
}

/// Whether the operative decisions redact one enforcement target.
pub(crate) fn decision_redacts_target(event: &Value, target: DecisionTarget) -> bool {
    read_event_decisions(event)
        .iter()
        .any(|decision| decision.redacts_target(target))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn actor(kind: &str, id: &str) -> DecisionActor {
        DecisionActor {
            kind: kind.into(),
            id: id.into(),
        }
    }

    #[test]
    fn core_action_parses_comma_targets_and_reason() {
        let action = json!({
            "id": "decision-action",
            "typeId": "core.decision",
            "config": {
                "action": "suppress",
                "targets": "feed,tts",
                "reason": "blocked-term"
            }
        });
        let decision = decision_from_core_action(&action, "rule-1", DecisionStatus::Final).unwrap();
        assert_eq!(decision.action, DecisionAction::Suppress);
        assert!(decision.blocks_target(DecisionTarget::Feed));
        assert!(decision.blocks_target(DecisionTarget::Tts));
        assert!(!decision.blocks_target(DecisionTarget::Automation));
        assert_eq!(decision.reasons, vec!["blocked-term"]);
        assert_eq!(decision.decider.kind, "core-rules");
    }

    #[test]
    fn target_specific_decisions_do_not_erase_each_other() {
        let mut feed =
            EventDecision::suppress(actor("processor", "feed"), vec![DecisionTarget::Feed]);
        feed.status = DecisionStatus::Final;
        let mut tts = EventDecision::suppress(actor("processor", "tts"), vec![DecisionTarget::Tts]);
        tts.status = DecisionStatus::Final;
        let reduced = reduce_event_decisions(vec![feed, tts]);
        assert_eq!(reduced.len(), 2);
        assert!(reduced
            .iter()
            .any(|decision| decision.blocks_target(DecisionTarget::Feed)));
        assert!(reduced
            .iter()
            .any(|decision| decision.blocks_target(DecisionTarget::Tts)));
    }

    #[test]
    fn broad_decision_is_narrowed_to_targets_it_wins() {
        let mut broad = EventDecision::suppress(actor("processor", "broad"), Vec::new());
        broad.status = DecisionStatus::Final;
        let mut manual_allow = EventDecision::allow(actor("core-rules", "manual"));
        manual_allow.targets = vec![DecisionTarget::Feed];
        manual_allow.status = DecisionStatus::Final;
        let reduced = reduce_event_decisions(vec![broad, manual_allow]);
        let broad = reduced
            .iter()
            .find(|decision| decision.decider.id == "broad")
            .unwrap();
        assert!(!broad.blocks_target(DecisionTarget::Feed));
        assert!(broad.blocks_target(DecisionTarget::Tts));
        assert!(reduced
            .iter()
            .find(|decision| decision.decider.id == "manual")
            .unwrap()
            .covers_target(DecisionTarget::Feed));
    }

    #[test]
    fn operative_allow_outranks_degraded_suppress() {
        let mut degraded =
            EventDecision::suppress(actor("processor", "unhealthy"), vec![DecisionTarget::Tts]);
        degraded.status = DecisionStatus::Degraded;
        let mut allow = EventDecision::allow(actor("processor", "healthy"));
        allow.targets = vec![DecisionTarget::Tts];
        let reduced = reduce_event_decisions(vec![degraded, allow]);
        assert_eq!(reduced.len(), 1);
        assert_eq!(reduced[0].action, DecisionAction::Allow);
        assert_eq!(reduced[0].decider.id, "healthy");
    }

    #[test]
    fn degraded_state_surfaces_when_no_operative_decision_exists() {
        let mut degraded = EventDecision::suppress(actor("processor", "unhealthy"), Vec::new());
        degraded.status = DecisionStatus::Degraded;
        let reduced = reduce_event_decisions(vec![degraded]);
        assert_eq!(reduced.len(), 1);
        assert_eq!(reduced[0].status, DecisionStatus::Degraded);
        assert!(!reduced[0].blocks_target(DecisionTarget::Tts));
    }

    #[test]
    fn provisional_lane_identifies_evidence_dependent_rules() {
        let raw_rule =
            json!({"filters": [{"path": "event.data.comment", "operator": "neq", "value": "x"}]});
        let evidence_rule = json!({"filters": [{"path": "event.intel.comment.spam.score", "operator": "is-false"}]});
        let nested_rule = json!({"anyOf": [[{"path": "intel.comment.spam.score", "operator": "gte", "value": "0.8"}]]});
        assert!(!record_uses_evidence_paths(&raw_rule));
        assert!(record_uses_evidence_paths(&evidence_rule));
        assert!(record_uses_evidence_paths(&nested_rule));
    }

    #[test]
    fn invalid_target_never_widens_to_every_target() {
        let action = json!({
            "id": "decision-action",
            "typeId": "core.decision",
            "config": {"action": "suppress", "targets": "feedd"}
        });
        assert!(decision_from_core_action(&action, "rule-1", DecisionStatus::Final).is_none());
    }

    #[test]
    fn malformed_target_array_never_widens_to_every_target() {
        let action = json!({
            "id": "decision-action",
            "typeId": "core.decision",
            "config": {"action": "suppress", "targets": [42]}
        });
        assert!(decision_from_core_action(&action, "rule-1", DecisionStatus::Final).is_none());
    }

    #[test]
    fn confidence_accepts_numeric_strings_and_rejects_malformed_values() {
        let valid = json!({
            "id": "decision-action",
            "typeId": "core.decision",
            "config": {"action": "suppress", "confidence": "0.75"}
        });
        let decision = decision_from_core_action(&valid, "rule-1", DecisionStatus::Final).unwrap();
        assert_eq!(decision.confidence, Some(0.75));
        for confidence in ["not-a-number", "2"] {
            let invalid = json!({
                "id": "decision-action",
                "typeId": "core.decision",
                "config": {"action": "suppress", "confidence": confidence}
            });
            assert!(decision_from_core_action(&invalid, "rule-1", DecisionStatus::Final).is_none());
        }
    }

    #[test]
    fn core_decision_config_uses_catalog_defaults_and_rejects_malformed_fields() {
        for config in [None, Some(json!({})), Some(json!({"targets": ""}))] {
            let parsed = parse_core_decision_config(config.as_ref()).unwrap();
            assert_eq!(parsed.action, DecisionAction::Suppress);
            assert!(parsed.targets.is_empty());
            assert_eq!(parsed.confidence, None);
            assert!(parsed.reasons.is_empty());
        }

        let parsed = parse_core_decision_config(Some(&json!({
            "action": "review",
            "targets": ["feed", "tts"],
            "reason": "spam, obfuscated"
        })))
        .unwrap();
        assert_eq!(parsed.action, DecisionAction::Review);
        assert_eq!(
            parsed.targets,
            vec![DecisionTarget::Feed, DecisionTarget::Tts]
        );
        assert_eq!(parsed.reasons, vec!["spam, obfuscated"]);

        for config in [
            json!(42),
            json!({"action": 42}),
            json!({"targets": "feed,,tts"}),
            json!({"targets": ["feed", ""]}),
            json!({"targets": ["feed", "feed"]}),
            json!({"reason": 42}),
            json!({"reasons": ["ok", 42]}),
            json!({"evidenceRefs": [42]}),
        ] {
            assert!(
                parse_core_decision_config(Some(&config)).is_none(),
                "{config}"
            );
        }
    }

    #[test]
    fn decisions_round_trip_through_intel_namespace() {
        let decision = decision_from_core_action(
            &json!({"id":"a","typeId":"core.decision","config":{"action":"review","targets":"feed"}}),
            "rule",
            DecisionStatus::Provisional,
        )
        .unwrap();
        let mut event = json!({"type":"tiktok.chat"});
        write_event_decisions(&mut event, std::slice::from_ref(&decision));
        assert_eq!(read_event_decisions(&event), vec![decision]);
    }

    #[test]
    fn processor_identity_is_host_stamped() {
        let mut decision = EventDecision::allow(actor("forged", "core-rules"));
        decision.action = DecisionAction::Suppress;
        let stamped = stamp_processor_decision(decision, "plugin", "decide").unwrap();
        assert_eq!(stamped.decider.kind, "processor");
        assert_eq!(stamped.decider.id, "plugin/decide");
    }
}
