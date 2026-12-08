//! Pre-filter event processor orchestration.
//!
//! Processors enrich existing host events before automation filters run. The
//! pipeline is fail-open: any processor timeout, crash, invalid response, or
//! missing capability passes the original event through, optionally stamped
//! with `intel.processing.status = "degraded"`. Processors never mutate raw
//! event fields; derived data merges only under the reserved `intel`
//! namespace.
//!
//! The module is split along the pipeline's natural boundaries:
//!
//! - [`index`] — the [`ContributionIndex`], rebuilt on lifecycle changes so
//!   manifest scans and activation reads stay off the hot path.
//! - [`execution`] — bounded fan-out over the shared [`PluginInvoker`](crate::plugin_invoker::PluginInvoker).
//! - [`merge`] — stable projection of outcomes into `event.intel`.
//! - [`state`] — per-processor health, metrics, and settings caches.
//! - [`status`] — the host-owned catalog behind the processors panel.

mod execution;
mod index;
mod merge;
mod state;
mod status;
#[cfg(test)]
mod tests;
mod types;

use super::{recover_rwlock_read, recover_rwlock_write, AppCore, Arc, AutomationEvent, Value};

#[cfg(test)]
pub(crate) use execution::resolve_processor_inputs;
pub(crate) use execution::{
    execute_decision_processors, execute_processors, run_single_processor, ProcessorTelemetry,
    ProcessorTestRequest,
};
#[cfg(test)]
pub(crate) use index::collect_eligible_processors;
pub(crate) use index::{declared_processors, ContributionIndex};
pub(crate) use merge::merge_processor_outcomes;
#[cfg(test)]
pub(crate) use state::{processor_retry_allowed, record_processor_success};
pub(crate) use state::{ProcessorMetrics, ProcessorSettingsStore};
pub(crate) use status::processor_status_entries;
pub(crate) use types::{
    EligibleProcessor, ProcessorError, ProcessorKey, ProcessorOutcome, ProcessorTestOutcome,
    TimedEnrichment,
};

/// Bound on concurrent in-flight processor calls per event. Live chat must
/// never spawn an unbounded fan-out of plugin calls.
pub(crate) const MAX_CONCURRENT_PROCESSORS: usize = 4;
/// Bound on concurrent in-flight processor calls across all events.
/// Overlapping live bursts shed load with `Overloaded` instead of queueing.
pub(crate) const MAX_TOTAL_PROCESSOR_SLOTS: usize = 16;
/// Largest serialized enrich request accepted on the hot path. Host-built
/// events are small; anything beyond this is rejected as input-too-large
/// instead of being handed to a plugin.
pub(crate) const MAX_PROCESSOR_EVENT_BYTES: usize = 256 * 1024;

/// Ensures automation-time speech consumers always have a stable candidate.
/// TextIntel can replace this fallback with a normalized spoken rendering; in
/// its absence the candidate is explicitly raw, never silently absent.
fn ensure_fallback_tts_candidate(event: &mut Value) {
    if !matches!(
        event.get("type").and_then(Value::as_str),
        Some("tiktok.chat" | "live.chat")
    ) || event.pointer("/intel/comment/tts").is_some()
    {
        return;
    }
    let Some(text) = event
        .pointer("/data/comment")
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        return;
    };
    if text.trim().is_empty() {
        return;
    }
    if event.get("intel").is_none_or(|value| !value.is_object()) {
        event["intel"] = Value::Object(Default::default());
    }
    if event["intel"]
        .get("comment")
        .is_none_or(|value| !value.is_object())
    {
        event["intel"]["comment"] = Value::Object(Default::default());
    }
    event["intel"]["comment"]["tts"] = serde_json::json!({
        "text": text,
        "source": "raw",
        "speak": true,
    });
}

/// Central speech enforcement on the post-decision projection. Raw event data
/// remains immutable; the stable TTS candidate is the controlled projection.
fn enforce_tts_decision_projection(event: &mut Value) {
    let decision = crate::decision_engine::read_event_decisions(event)
        .into_iter()
        .find(|decision| {
            decision.blocks_target(tiktools_plugin_api::DecisionTarget::Tts)
                || decision.redacts_target(tiktools_plugin_api::DecisionTarget::Tts)
        });
    let Some(decision) = decision else {
        return;
    };
    if event.get("intel").is_none_or(|value| !value.is_object()) {
        event["intel"] = Value::Object(Default::default());
    }
    if event["intel"]
        .get("comment")
        .is_none_or(|value| !value.is_object())
    {
        event["intel"]["comment"] = Value::Object(Default::default());
    }
    event["intel"]["comment"]["tts"] = serde_json::json!({
        "text": "",
        "source": "decision",
        "speak": false,
        "reason": decision
            .reasons
            .first()
            .cloned()
            .unwrap_or_else(|| "decision".to_owned()),
    });
}

impl AppCore {
    /// Rebuilds the contribution index from current plugin availability and
    /// activation. Called on install, uninstall, enable, and disable — never
    /// on the enrich hot path.
    pub(crate) fn rebuild_processor_index(&self) {
        let index = ContributionIndex::build(&self.plugins, &self.capabilities, |id| {
            self.plugin_ready(id)
        });
        *recover_rwlock_write(&self.processor_state.index, "processor index") = index;
    }

    pub(crate) fn eligible_processors(&self, event_type: &str) -> Vec<EligibleProcessor> {
        recover_rwlock_read(&self.processor_state.index, "processor index").eligible_for(event_type)
    }

    /// Runs the evidence enrichment pipeline over one canonical automation
    /// event. Without eligible processors the event returns unchanged;
    /// otherwise every failure fails open to the raw event.
    pub(crate) async fn enrich_automation_event(
        self: &Arc<Self>,
        envelope: AutomationEvent,
    ) -> Result<AutomationEvent, &'static str> {
        // A processor may execute arbitrary plugin code and load private
        // settings before returning an enrichment. Unsupported delegated
        // observation must fail before either operation, not fail open to an
        // unscoped Owner event.
        if self.is_shutdown() {
            return Err("host is shutting down");
        }
        envelope.context().require_owner()?;
        if envelope.context().depth() >= 3 {
            return Err("automation event depth limit reached");
        }
        let event = envelope.payload();
        let Some(event_type) = event.get("type").and_then(Value::as_str) else {
            return Ok(envelope);
        };
        let eligible = self.eligible_processors(event_type);
        let (evidence_eligible, decision_eligible): (Vec<_>, Vec<_>) = eligible
            .into_iter()
            .partition(|processor| processor.descriptor.stage.is_evidence());
        let invoker = crate::plugin_invoker::PluginInvoker::new(Arc::clone(&self.plugins));
        // `intel` is a host-reserved output namespace, never part of raw input.
        // Strip forged or replayed intel before evidence extraction. Fast-lane
        // decisions are first read into host memory, then re-applied only after
        // evidence merges; plugin payloads cannot smuggle evidence or prior
        // decisions into the pipeline.
        let admission_decisions = crate::decision_engine::read_event_decisions(event);
        let mut raw_event = event.clone();
        crate::decision_engine::strip_host_intel(&mut raw_event);
        // Chat command fields are a pure function of the comment, so the host
        // derives them here rather than trusting whatever a replayed or
        // plugin-emitted envelope carries. Live envelopes already carry the
        // same values from construction; this overwrite is a no-op for them
        // and the authoritative parse for fired or emitted ones.
        crate::contracts::canonicalize_chat_event(&mut raw_event);
        let mut outcomes = execute_processors(
            &invoker,
            &self.processor_state.health,
            &self.processor_state.metrics,
            &self.processor_state.slots,
            |id| self.processor_settings_for(id),
            evidence_eligible,
            &raw_event,
        )
        .await;
        // Do not merge a result returned by an instance quarantined while
        // its async call was pending. Full admission still requires a fence
        // spanning all effects and the quarantine transition.
        outcomes.retain(|(_, plugin_id, _, _)| !self.plugin_apply_quarantined(plugin_id));
        if self.is_shutdown() {
            return Err("host is shutting down");
        }
        envelope.context().require_owner()?;
        let mut enriched = merge_processor_outcomes(raw_event, &outcomes);
        ensure_fallback_tts_candidate(&mut enriched);

        // Manual rules are the authoritative deterministic decision layer.
        // They evaluate after evidence merges, so filters may use stable
        // `intel.*` evidence. They intentionally evaluate before prior
        // fast-lane decisions are re-attached: decision rules consume evidence,
        // not their own control-plane output. Reduction remains target-aware,
        // so a manual feed rule does not erase an unrelated TTS decision.
        let core_decisions = self
            .evaluate_core_decision_rules(&enriched, tiktools_plugin_api::DecisionStatus::Final);
        let mut initial_decisions = admission_decisions;
        initial_decisions.extend(core_decisions);
        crate::decision_engine::write_event_decisions(&mut enriched, &initial_decisions);

        if !decision_eligible.is_empty() {
            execute_decision_processors(
                execution::DecisionExecutionContext {
                    invoker: &invoker,
                    health: &self.processor_state.health,
                    metrics: &self.processor_state.metrics,
                    slots: &self.processor_state.slots,
                },
                |id| self.processor_settings_for(id),
                |id| self.plugin_apply_quarantined(id),
                decision_eligible,
                &mut enriched,
            )
            .await;
            if self.is_shutdown() {
                return Err("host is shutting down");
            }
            envelope.context().require_owner()?;
        }
        if crate::decision_engine::read_event_decisions(&enriched).is_empty()
            && enriched
                .pointer("/intel/processing/status")
                .and_then(Value::as_str)
                == Some("degraded")
        {
            crate::decision_engine::extend_event_decisions(
                &mut enriched,
                [crate::decision_engine::degraded_decision()],
            );
        }
        enforce_tts_decision_projection(&mut enriched);
        Ok(envelope.replace_payload(enriched))
    }

    /// Settings object delivered inside enrich requests. Reloads from disk
    /// only after a UI save bumped the revision; corrupt or missing files
    /// degrade to null so the plugin falls back to its defaults.
    pub(crate) fn processor_settings_for(&self, plugin_id: &str) -> Value {
        self.processor_state.settings.settings_for(plugin_id, || {
            self.plugins
                .get(plugin_id)
                .and_then(|plugin| {
                    self.capabilities
                        .load_plugin_settings(&plugin.manifest)
                        .ok()
                })
                .filter(|settings| settings.is_object() || settings.is_null())
                .unwrap_or(Value::Null)
        })
    }

    pub(crate) fn bump_processor_settings_revision(&self, plugin_id: &str) {
        self.processor_state.settings.bump_revision(plugin_id);
    }

    pub(crate) async fn test_processor(
        &self,
        plugin_id: &str,
        processor_id: &str,
        event: Value,
    ) -> ProcessorTestOutcome {
        let invoker = crate::plugin_invoker::PluginInvoker::new(Arc::clone(&self.plugins));
        run_single_processor(
            &invoker,
            &self.capabilities,
            ProcessorTelemetry {
                health: &self.processor_state.health,
                metrics: &self.processor_state.metrics,
            },
            |id| self.plugin_ready(id),
            |id| self.processor_settings_for(id),
            ProcessorTestRequest {
                plugin_id,
                processor_id,
                event,
            },
        )
        .await
    }

    pub(crate) fn processor_status_snapshot(&self) -> Value {
        processor_status_entries(
            &self.plugins,
            &self.capabilities,
            |id| self.plugin_ready(id),
            &self.processor_state.health,
            &self.processor_state.metrics,
        )
    }
}
