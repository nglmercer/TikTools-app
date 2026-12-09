//! Spontaneous plugin-event polling.

use crate::helpers::{
    declared_event_types, fresh_poll_context, parse_plugin_progress, parse_polled_events,
    PLUGIN_POLL_DEADLINE, PLUGIN_PROGRESS_CAPABILITY,
};
use crate::AppCore;
use serde_json::json;
use std::sync::Arc;

impl AppCore {
    pub(crate) async fn poll_plugin_events(self: &Arc<Self>) {
        self.sync_hotkey_bindings().await;
        let candidates: Vec<(String, Vec<String>)> = self
            .plugins
            .list()
            .into_iter()
            .filter(|plugin| self.plugin_ready(&plugin.manifest.id))
            // Declarative packages publish no spontaneous events; the host
            // interprets their actions on demand instead of polling them.
            .filter(|plugin| {
                plugin.manifest.runtime != tiktools_plugin_api::PluginRuntimeKind::Declarative
            })
            .filter_map(|plugin| {
                let declared = declared_event_types(&plugin.manifest);
                let reports_progress = self
                    .capabilities
                    .require_capability(&plugin.manifest, PLUGIN_PROGRESS_CAPABILITY)
                    .is_ok();
                // Progress-only plugins are started by an explicit action
                // (for example TTS prepare/speak). Do not launch them during
                // the global poll just to discover that they need a model.
                if declared.is_empty() && (!reports_progress || !plugin.running) {
                    return None;
                }
                if !declared.is_empty()
                    && self
                        .capabilities
                        .require_capability(
                            &plugin.manifest,
                            tiktools_plugin_api::capabilities::EVENTS_PUBLISH,
                        )
                        .is_err()
                {
                    return None;
                }
                Some((plugin.manifest.id.clone(), declared))
            })
            .collect();
        if candidates.is_empty() {
            return;
        }
        // Preserve the remembered event's private authority boundary: only
        // Owner payloads are eligible to become fresh native plugin context.
        let source = fresh_poll_context(&self.automation_context().0.unwrap_or_else(|| json!({})));
        const MAX_CONCURRENT_POLLS: usize = 6;
        let invoker = crate::plugin_invoker::PluginInvoker::new(Arc::clone(&self.plugins));
        let mut tasks = tokio::task::JoinSet::new();
        for (plugin_id, declared) in candidates {
            if !self.plugin_retry_allowed(&plugin_id) {
                continue;
            }
            let request = serde_json::to_value(tiktools_plugin_sdk::PluginCall::Poll)
                .expect("poll call should always serialize");
            let plugin_id_for_call = plugin_id.clone();
            let declared_for_task = declared.clone();
            let invoker_for_task = invoker.clone();
            tasks.spawn(async move {
                let response = match invoker_for_task
                    .call_poll_identified(&plugin_id_for_call, &request, PLUGIN_POLL_DEADLINE)
                    .await
                {
                    Ok(Some(response)) => Some(Ok(response)),
                    Ok(None) => None,
                    Err(crate::plugin_invoker::InvokeError::Timeout) => {
                        Some(Err("plugin poll timed out".to_owned()))
                    }
                    Err(crate::plugin_invoker::InvokeError::QueueTimeout) => {
                        // The poll never started (queued behind other work
                        // past its deadline): shed this tick silently
                        // instead of escalating plugin retry backoff for
                        // work the plugin never ran. The next tick polls
                        // again.
                        tracing::debug!(
                            plugin = %plugin_id_for_call,
                            "plugin poll shed while queued"
                        );
                        None
                    }
                    Err(
                        crate::plugin_invoker::InvokeError::Unavailable(reason)
                        | crate::plugin_invoker::InvokeError::Plugin(reason),
                    ) => Some(Err(reason)),
                };
                (plugin_id, declared_for_task, response)
            });
            if tasks.len() >= MAX_CONCURRENT_POLLS {
                if let Some(Ok((plugin_id, declared, Some(response)))) = tasks.join_next().await {
                    self.handle_poll_outcome(plugin_id, declared, response, &source)
                        .await;
                }
            }
        }
        // Outcomes are processed as each poll completes: a slow sibling
        // must not delay another plugin's events behind a batch drain.
        while let Some(joined) = tasks.join_next().await {
            if let Ok((plugin_id, declared, Some(response))) = joined {
                self.handle_poll_outcome(plugin_id, declared, response, &source)
                    .await;
            }
        }
    }

    /// Validates one completed poll response and publishes its events
    /// immediately. Runs per completion (not per batch) so fast plugins
    /// never wait for slow siblings.
    pub(crate) async fn handle_poll_outcome(
        self: &Arc<Self>,
        plugin_id: String,
        _declared: Vec<String>,
        response: Result<(u64, serde_json::Value), String>,
        source: &serde_json::Value,
    ) {
        // Discard responses received after quarantine, including errors: an
        // old instance must not publish events or mutate its health state.
        if self.plugin_apply_quarantined(&plugin_id) {
            return;
        }
        let (generation, response) = match response {
            Ok(response) => response,
            Err(error) => {
                self.record_plugin_failure(&plugin_id, error);
                return;
            }
        };
        // The result belongs to a particular worker, not merely a plugin ID.
        // Hold delivery admission while handling the complete poll batch so
        // a package transaction cannot begin between validation and publish.
        let Some(_delivery) = self
            .plugins
            .try_reserve_event_delivery(&plugin_id, generation)
        else {
            return;
        };
        // The catalog candidate was captured before the call and can refer to
        // a prior package. Authorize against this worker's immutable manifest.
        let manifest = _delivery.manifest();
        let Some(current) = self.plugins.get(&plugin_id) else {
            return;
        };
        if !self.plugin_ready(&plugin_id) {
            return;
        }
        let events_allowed = self
            .capabilities
            .require_capability(manifest, tiktools_plugin_api::capabilities::EVENTS_PUBLISH)
            .is_ok()
            && self
                .capabilities
                .require_capability(
                    &current.manifest,
                    tiktools_plugin_api::capabilities::EVENTS_PUBLISH,
                )
                .is_ok();
        let declared = if events_allowed {
            let current_types = declared_event_types(&current.manifest);
            declared_event_types(manifest)
                .into_iter()
                .filter(|event| current_types.contains(event))
                .collect()
        } else {
            Vec::new()
        };
        let progress_allowed = self
            .capabilities
            .require_capability(manifest, PLUGIN_PROGRESS_CAPABILITY)
            .is_ok()
            && self
                .capabilities
                .require_capability(&current.manifest, PLUGIN_PROGRESS_CAPABILITY)
                .is_ok();
        let live_ingest_allowed = self
            .capabilities
            .require_capability(manifest, tiktools_plugin_api::capabilities::LIVE_INGEST)
            .is_ok()
            && self
                .capabilities
                .require_capability(
                    &current.manifest,
                    tiktools_plugin_api::capabilities::LIVE_INGEST,
                )
                .is_ok();
        if !events_allowed && !progress_allowed {
            return;
        }
        let response = match tiktools_plugin_sdk::decode_plugin_result(response) {
            Ok(response) => response,
            Err(error) => {
                self.record_plugin_failure(&plugin_id, error.to_string());
                return;
            }
        };
        self.record_plugin_success(&plugin_id);
        if let Some(progress) = progress_allowed
            .then(|| parse_plugin_progress(&response))
            .flatten()
        {
            // Poll progress travels on the domain topic; the legacy
            // push was removed with the migrated duplicates.
            let state = match progress.state {
                crate::ipc::messages::PluginProgressState::Downloading => "downloading",
                crate::ipc::messages::PluginProgressState::Loading => "loading",
                crate::ipc::messages::PluginProgressState::Ready => "ready",
                crate::ipc::messages::PluginProgressState::Failed => "failed",
            };
            self.events
                .publish_domain(crate::events::DomainEvent::PluginProgress {
                    plugin_id: plugin_id.clone(),
                    state: state.to_owned(),
                    progress: progress.progress,
                    message: progress.message,
                });
        }
        // Plugin-authored poll logs are operational notes (queue
        // overflow, backend transitions), never key contents: surface
        // them so a struggling plugin cannot look healthy.
        for log in response.logs.iter().take(8) {
            tracing::warn!(plugin = %plugin_id, message = %log, "plugin poll reported a warning");
        }
        let parsed = parse_polled_events(&declared, &response);
        let dropped = parsed.dropped();
        if dropped > 0 {
            self.record_plugin_drops(&plugin_id, dropped);
            tracing::warn!(
                plugin = %plugin_id,
                polled = response.events.len(),
                accepted = parsed.events.len(),
                truncated = parsed.truncated,
                undeclared = parsed.undeclared,
                invalid = parsed.invalid,
                "plugin poll events dropped during validation"
            );
        } else if !parsed.events.is_empty() {
            tracing::debug!(
                plugin = %plugin_id,
                polled = response.events.len(),
                accepted = parsed.events.len(),
                "plugin poll events accepted"
            );
        }
        for (event_type, data) in parsed.events {
            if self.plugin_apply_quarantined(&plugin_id) {
                return;
            }
            if crate::live_platforms::is_live_ingest_event(&event_type) {
                if !live_ingest_allowed {
                    self.record_plugin_drops(&plugin_id, 1);
                    continue;
                }
                match self.ingest_live_platform_batch(&plugin_id, data).await {
                    Ok(outcome) if outcome.rejected > 0 => {
                        self.record_plugin_drops(&plugin_id, outcome.rejected as u64);
                    }
                    Ok(_) => {}
                    Err(_) => self.record_plugin_drops(&plugin_id, 1),
                }
                continue;
            }
            tracing::debug!(
                plugin = %plugin_id,
                event_type = %event_type,
                "validated plugin event entering automation"
            );
            // `publish_automation_event` publishes the authoritative
            // `plugin.event` domain event (and records diagnostics)
            // before enrichment/execution, so control-plane visibility
            // never depends on automation success.
            let Ok(event) = self.make_plugin_event(
                &plugin_id,
                source,
                &event_type,
                data,
                &crate::automation_runtime::context::ExecutionContext::owner(),
            ) else {
                continue;
            };
            self.publish_automation_event(event).await;
        }
    }
}
