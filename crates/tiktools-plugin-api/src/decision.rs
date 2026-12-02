//! Provider-neutral decision contract produced after evidence enrichment.
//!
//! Decisions are data, not side effects. A processor, rules evaluator, or
//! future agent returns an [`EventDecision`]; the host remains the only
//! enforcement boundary and decides how each [`DecisionTarget`] is applied.
//! Raw event fields stay immutable: enforcement happens on projections such
//! as presentation, speech, automation matching, and points effects.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Current version of the serialized [`EventDecision`] contract.
pub const EVENT_DECISION_SCHEMA_VERSION: u32 = 1;
/// Most reasons carried by one decision.
pub const MAX_DECISION_REASONS: usize = 8;
/// Most evidence references carried by one decision.
pub const MAX_DECISION_EVIDENCE_REFS: usize = 16;
/// Longest reason string in characters.
pub const MAX_DECISION_REASON_CHARS: usize = 128;
/// Longest evidence reference in characters.
pub const MAX_DECISION_EVIDENCE_REF_CHARS: usize = 160;
/// Longest decision identifier component in characters.
pub const MAX_DECISION_ID_CHARS: usize = 160;

/// Enforcement action requested by a decision.
#[derive(
    Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq, PartialOrd, Ord,
)]
#[serde(rename_all = "kebab-case")]
pub enum DecisionAction {
    /// No restriction. This is explicit evidence of evaluation, not merely an
    /// absent decision.
    Allow,
    /// Keep the event visible but mark it for operator review.
    Review,
    /// Hide the sensitive text while preserving the event shell/metadata.
    Redact,
    /// Suppress the event in the selected targets (hide in feed, mute TTS,
    /// skip automation or points).
    Suppress,
    /// Drop the event from every selected target. This is the strongest
    /// non-destructive enforcement action; the immutable raw event may still
    /// exist in the host journal.
    Drop,
}

impl DecisionAction {
    /// Every supported action in stable severity order.
    pub const ALL: [Self; 5] = [
        Self::Allow,
        Self::Review,
        Self::Redact,
        Self::Suppress,
        Self::Drop,
    ];

    /// Stable serialized spelling of this action.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Review => "review",
            Self::Redact => "redact",
            Self::Suppress => "suppress",
            Self::Drop => "drop",
        }
    }

    /// Relative enforcement severity used when several decisions conflict.
    pub fn severity(self) -> u8 {
        match self {
            Self::Allow => 0,
            Self::Review => 1,
            Self::Redact => 2,
            Self::Suppress => 3,
            Self::Drop => 4,
        }
    }
}

/// A host projection or effect plane a decision can target.
#[derive(
    Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[serde(rename_all = "kebab-case")]
pub enum DecisionTarget {
    /// Visual LIVE feed/presentation projections.
    Feed,
    /// Automation matching and automation-executed effects.
    Automation,
    /// Speech synthesis consumers.
    Tts,
    /// Direct points/rewards effects.
    Points,
}

impl DecisionTarget {
    /// Every enforcement target in stable evaluation order.
    pub const ALL: [Self; 4] = [Self::Feed, Self::Automation, Self::Tts, Self::Points];

    /// Stable serialized spelling of this target.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Feed => "feed",
            Self::Automation => "automation",
            Self::Tts => "tts",
            Self::Points => "points",
        }
    }
}

/// Evaluation state of a decision. Absence of evidence must never be treated
/// as a clean/allow decision.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum DecisionStatus {
    /// The decider completed and this is the operative decision.
    Final,
    /// A fast decision made before deeper evidence is available.
    Provisional,
    /// The decider could not determine an outcome.
    Unknown,
    /// Evaluation was incomplete because a dependency failed or timed out.
    Degraded,
    /// No applicable decider evaluated the event.
    NotEvaluated,
}

/// Identity and revision of the policy that produced a decision.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DecisionPolicyRef {
    /// Stable policy identifier.
    pub id: String,
    /// Optional policy revision/generation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<u64>,
}

/// Identity of the entity that produced a decision.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DecisionActor {
    /// Actor kind, for example `core-rules`, `processor`, or `agent`.
    pub kind: String,
    /// Stable actor identifier, for example a rule/action id or processor id.
    pub id: String,
}

/// One typed, auditable decision proposal. The host validates these values
/// and reduces overlapping proposals before writing operative decisions under
/// `event.intel.decisions`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EventDecision {
    /// Decision contract version; currently [`EVENT_DECISION_SCHEMA_VERSION`].
    pub schema_version: u32,
    /// Evaluation state of this decision.
    pub status: DecisionStatus,
    /// Requested enforcement action.
    pub action: DecisionAction,
    /// Targets this decision applies to. An empty list means every target
    /// meaningful for the action.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<DecisionTarget>,
    /// Optional confidence in the action, `0.0..=1.0`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
    /// Short machine/operator-readable reason codes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reasons: Vec<String>,
    /// Event paths or evidence references that explain the decision.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence_refs: Vec<String>,
    /// Policy identity and revision, when the decision came from versioned rules.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<DecisionPolicyRef>,
    /// Entity that produced the decision.
    pub decider: DecisionActor,
}

impl EventDecision {
    /// Builds an explicit final allow decision.
    pub fn allow(decider: DecisionActor) -> Self {
        Self {
            schema_version: EVENT_DECISION_SCHEMA_VERSION,
            status: DecisionStatus::Final,
            action: DecisionAction::Allow,
            targets: Vec::new(),
            confidence: None,
            reasons: Vec::new(),
            evidence_refs: Vec::new(),
            policy: None,
            decider,
        }
    }

    /// Builds a final suppression decision for the selected targets.
    pub fn suppress(decider: DecisionActor, targets: Vec<DecisionTarget>) -> Self {
        Self {
            action: DecisionAction::Suppress,
            targets,
            ..Self::allow(decider)
        }
    }

    /// Returns true when `target` is covered by this decision. An empty
    /// target list means every target.
    pub fn covers_target(&self, target: DecisionTarget) -> bool {
        self.targets.is_empty() || self.targets.contains(&target)
    }

    /// Returns true when this operative decision suppresses or drops a target.
    /// Final and explicitly provisional decisions are enforceable; unknown,
    /// degraded, and not-evaluated states are never treated as clean or as
    /// enforceable suppression.
    pub fn blocks_target(&self, target: DecisionTarget) -> bool {
        matches!(
            self.status,
            DecisionStatus::Final | DecisionStatus::Provisional
        ) && matches!(self.action, DecisionAction::Suppress | DecisionAction::Drop)
            && self.covers_target(target)
    }

    /// Returns true when this operative decision redacts a target.
    pub fn redacts_target(&self, target: DecisionTarget) -> bool {
        matches!(
            self.status,
            DecisionStatus::Final | DecisionStatus::Provisional
        ) && self.action == DecisionAction::Redact
            && self.covers_target(target)
    }

    /// Validates version, bounds, confidence, and duplicate targets.
    pub fn validate(&self) -> Result<(), DecisionError> {
        if self.schema_version != EVENT_DECISION_SCHEMA_VERSION {
            return Err(DecisionError::UnsupportedVersion(self.schema_version));
        }
        check_text(&self.decider.kind, "decider.kind", MAX_DECISION_ID_CHARS)?;
        check_text(&self.decider.id, "decider.id", MAX_DECISION_ID_CHARS)?;
        if self.decider.kind.trim().is_empty() || self.decider.id.trim().is_empty() {
            return Err(DecisionError::EmptyIdentifier);
        }
        if let Some(policy) = &self.policy {
            check_text(&policy.id, "policy.id", MAX_DECISION_ID_CHARS)?;
            if policy.id.trim().is_empty() {
                return Err(DecisionError::EmptyIdentifier);
            }
        }
        if let Some(confidence) = self.confidence {
            if !confidence.is_finite() || !(0.0..=1.0).contains(&confidence) {
                return Err(DecisionError::ConfidenceOutOfRange);
            }
        }
        if self.reasons.len() > MAX_DECISION_REASONS {
            return Err(DecisionError::TooMany {
                field: "reasons",
                max: MAX_DECISION_REASONS,
            });
        }
        for reason in &self.reasons {
            check_text(reason, "reasons", MAX_DECISION_REASON_CHARS)?;
        }
        if self.evidence_refs.len() > MAX_DECISION_EVIDENCE_REFS {
            return Err(DecisionError::TooMany {
                field: "evidenceRefs",
                max: MAX_DECISION_EVIDENCE_REFS,
            });
        }
        for reference in &self.evidence_refs {
            check_text(reference, "evidenceRefs", MAX_DECISION_EVIDENCE_REF_CHARS)?;
        }
        let mut targets = self.targets.clone();
        targets.sort_unstable();
        if targets.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(DecisionError::DuplicateTarget);
        }
        Ok(())
    }
}

fn check_text(value: &str, field: &'static str, max: usize) -> Result<(), DecisionError> {
    if value.chars().count() > max {
        return Err(DecisionError::TooLong { field, max });
    }
    Ok(())
}

/// Why a decision payload was rejected.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DecisionError {
    /// The payload declares an unsupported contract version.
    #[error("unsupported decision schema version {0}")]
    UnsupportedVersion(u32),
    /// A required identifier is empty.
    #[error("decision identifiers must be non-empty")]
    EmptyIdentifier,
    /// Confidence is not finite or outside `0.0..=1.0`.
    #[error("decision confidence must be within 0.0..=1.0")]
    ConfidenceOutOfRange,
    /// A bounded string is too long.
    #[error("decision field `{field}` exceeds {max} characters")]
    TooLong {
        /// Field path.
        field: &'static str,
        /// Character limit.
        max: usize,
    },
    /// A bounded list has too many entries.
    #[error("decision field `{field}` allows at most {max} entries")]
    TooMany {
        /// Field path.
        field: &'static str,
        /// Entry limit.
        max: usize,
    },
    /// The same target appeared more than once.
    #[error("decision targets must be unique")]
    DuplicateTarget,
    /// The value does not have the decision shape.
    #[error("decision payload is not the expected shape: {0}")]
    Shape(String),
}

/// Parses and validates one decision JSON value, returning its canonical form.
pub fn canonical_event_decision(value: &Value) -> Result<EventDecision, DecisionError> {
    let decision: EventDecision = serde_json::from_value(value.clone())
        .map_err(|error| DecisionError::Shape(error.to_string()))?;
    decision.validate()?;
    Ok(decision)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn actor() -> DecisionActor {
        DecisionActor {
            kind: "test".into(),
            id: "actor".into(),
        }
    }

    #[test]
    fn action_and_target_constants_match_the_serialized_contract() {
        for action in DecisionAction::ALL {
            let value = serde_json::to_value(action).unwrap();
            assert_eq!(value, json!(action.as_str()));
            let parsed: DecisionAction = serde_json::from_value(value).unwrap();
            assert_eq!(parsed, action);
        }
        for target in DecisionTarget::ALL {
            let value = serde_json::to_value(target).unwrap();
            assert_eq!(value, json!(target.as_str()));
            let parsed: DecisionTarget = serde_json::from_value(value).unwrap();
            assert_eq!(parsed, target);
        }
    }

    #[test]
    fn decision_round_trip_and_target_semantics() {
        let mut decision = EventDecision::suppress(actor(), vec![DecisionTarget::Tts]);
        decision.reasons.push("spam".into());
        decision.validate().unwrap();
        assert!(decision.blocks_target(DecisionTarget::Tts));
        assert!(!decision.blocks_target(DecisionTarget::Feed));
        let value = serde_json::to_value(&decision).unwrap();
        let canonical = canonical_event_decision(&value).unwrap();
        assert_eq!(canonical, decision);
    }

    #[test]
    fn empty_targets_cover_every_target() {
        let decision = EventDecision::suppress(actor(), Vec::new());
        assert!(decision.blocks_target(DecisionTarget::Feed));
        assert!(decision.blocks_target(DecisionTarget::Automation));
    }

    #[test]
    fn invalid_decisions_are_rejected() {
        let mut duplicate =
            EventDecision::suppress(actor(), vec![DecisionTarget::Feed, DecisionTarget::Feed]);
        assert!(duplicate.validate().is_err());
        duplicate.targets.clear();
        duplicate.confidence = Some(1.5);
        assert!(duplicate.validate().is_err());
        assert!(canonical_event_decision(&json!({"schemaVersion": 2})).is_err());
    }
}
