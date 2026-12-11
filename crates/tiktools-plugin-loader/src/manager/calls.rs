//! Bounded call admission, deadline enforcement, isolated preparation and generation-bound
//! result delivery.

use super::{lock_poisoned, PluginManager, PROCESS_FIRST_CALL_GRACE};
use crate::{
    quickjs::{native_addons_allowed, untrusted_native_addons},
    worker::{CallResponder, QueuedCall, RunningInstance, WorkerMsg},
    PluginLoaderError,
};
use serde_json::Value;
use std::{
    sync::{atomic::Ordering, Arc},
    time::{Duration, Instant},
};
use tiktools_plugin_api::{sync::recover_rwlock_read, PluginRuntimeKind};
use tokio::sync::oneshot;

struct EnqueuedCall {
    instance: Arc<RunningInstance>,
    remaining: Duration,
    started: Arc<std::sync::atomic::AtomicBool>,
}

impl PluginManager {
    pub async fn call(&self, id: &str, request: &Value) -> Result<Value, PluginLoaderError> {
        self.call_with_timeout(id, request, Duration::from_secs(30))
            .await
    }

    /// Claims the cold-start grace for one process instance, if still
    /// unclaimed, and returns the deadline the caller must enforce.
    ///
    /// Tokio-side callers race a deadline against the worker-side waiter, so
    /// both must cover the same budget: without this, a fresh child still
    /// building its engine (seconds) is failed by the steady-state descriptor
    /// deadline (milliseconds) before the worker's own grace can warm it up.
    /// Exactly one first call per generation wins the swap; the worker's swap
    /// in [`Self::call_with_deadline`] then finds the grace already consumed,
    /// so concurrent first calls never double-extend it.
    pub fn claim_cold_start_grace(&self, id: &str, timeout: Duration) -> Duration {
        let cold_process = recover_rwlock_read(&self.instances, "plugin instances")
            .get(id)
            .filter(|instance| instance.kind == PluginRuntimeKind::Process)
            .is_some_and(|instance| instance.cold.swap(false, Ordering::AcqRel));
        if cold_process {
            timeout.max(PROCESS_FIRST_CALL_GRACE)
        } else {
            timeout
        }
    }

    /// Calls one plugin instance. Calls stay serialized per instance through
    /// its worker queue, so a slow call delays (but never starves) later
    /// calls to the same plugin. Keep processor plugins fast and never
    /// combine slow model preparation with enrichment in one process.
    ///
    /// TODO(protocol-v2): per-QoS-class instances or multiplexed process
    /// requests would let realtime processors skip ahead of background
    /// actions sharing one process.
    pub async fn call_with_timeout(
        &self,
        id: &str,
        request: &Value,
        timeout: Duration,
    ) -> Result<Value, PluginLoaderError> {
        self.call_with_deadline(id, request, Instant::now() + timeout)
            .await
    }

    /// Calls one plugin instance with an absolute deadline covering queueing
    /// plus execution. The worker discards requests that expire while queued
    /// instead of executing stale work; the waiter gives up at the same
    /// deadline. A timeout never removes an instance: it is a per-call
    /// failure the caller sheds (fail-open), while transport and protocol
    /// errors retire the generation so the next start loads fresh state.
    ///
    /// Process instances differ once: the first call of a generation gets
    /// cold-start grace (a fresh child may still be building its engine).
    /// A process call that overruns its budget times out in the worker
    /// without killing the child; the next call reclaims the late response
    /// and resyncs the framed stream. Retiring on this side's timeout
    /// instead would murder a healthy generation whenever a call merely
    /// waited in the queue behind earlier work (the normal case under a
    /// busy live), forcing a cold restart that re-enters the same queue.
    pub async fn call_with_deadline(
        &self,
        id: &str,
        request: &Value,
        deadline: Instant,
    ) -> Result<Value, PluginLoaderError> {
        self.call_generation_deadline(id, request, deadline, None)
            .await
    }

    /// Exact package identity captured before this runtime generation loaded.
    /// Missing identity keeps legacy Owner execution available, but cannot be
    /// used for delegated approval. A disk hash alone cannot identify code
    /// already loaded by a native worker.
    pub fn running_artifact_fingerprint(&self, id: &str) -> Option<String> {
        recover_rwlock_read(&self.instances, "plugin instances")
            .get(id)
            .and_then(|instance| instance.artifact_fingerprint.clone())
    }

    /// Prepare under the host's trusted catalog/settings lease. This reads
    /// package data and freezes it, but never runs initialization or plugin
    /// code. The resulting linear value still requires host final admission.
    pub fn prepare_isolated_call(
        &self,
        id: &str,
        artifact_digest: &str,
        snapshot_directory: std::path::PathBuf,
        settings: Value,
    ) -> Result<crate::PreparedIsolatedPlugin, PluginLoaderError> {
        if self
            .package_fences
            .lock()
            .map_err(|_| lock_poisoned("plugin package fences"))?
            .contains_key(id)
        {
            return Err(PluginLoaderError::RuntimeUnavailable(
                "plugin package mutation is active or requires recovery".into(),
            ));
        }
        let plugin = self
            .get(id)
            .ok_or_else(|| PluginLoaderError::NotFound(id.into()))?;
        if !plugin.available {
            return Err(PluginLoaderError::RuntimeUnavailable(
                "plugin is unavailable".into(),
            ));
        }
        if !plugin.manifest.native_addons.is_empty()
            && !native_addons_allowed(&plugin.manifest, plugin.source)
        {
            return Err(untrusted_native_addons(id));
        }
        let runtime = self.runtimes.get(plugin.manifest.runtime).ok_or_else(|| {
            PluginLoaderError::RuntimeUnavailable("plugin runtime is unavailable".into())
        })?;
        crate::PreparedIsolatedPlugin::new(
            plugin,
            runtime,
            snapshot_directory,
            artifact_digest,
            settings,
            Arc::clone(&self.isolated_admission),
        )
    }

    pub async fn call_with_generation(
        &self,
        id: &str,
        request: &Value,
        timeout: Duration,
        generation: u64,
    ) -> Result<Value, PluginLoaderError> {
        self.call_generation_deadline(id, request, Instant::now() + timeout, Some(generation))
            .await
    }

    fn enqueue_call(
        &self,
        id: &str,
        request: &Value,
        deadline: Instant,
        generation: Option<u64>,
        respond: CallResponder,
    ) -> Result<EnqueuedCall, PluginLoaderError> {
        let bytes = serde_json::to_vec(request)
            .map_err(|error| PluginLoaderError::Runtime(error.to_string()))?;
        if Instant::now() >= deadline {
            // Expired before the call was even queued: it never started
            // execution, so this is queue shedding, not a plugin timeout.
            return Err(PluginLoaderError::QueueTimeout(format!(
                "plugin `{id}` call already expired"
            )));
        }
        let (instance, remaining, sent, started) = {
            // Admission and enqueue are synchronous and ordered against package
            // reservation; never hold this mutex across the asynchronous reply.
            let fences = self
                .package_fences
                .lock()
                .map_err(|_| lock_poisoned("plugin package fences"))?;
            if fences.contains_key(id) {
                return Err(PluginLoaderError::RuntimeUnavailable(
                    "plugin package mutation is active or requires recovery".into(),
                ));
            }
            let instance = self
                .instances
                .read()
                .map_err(|_| lock_poisoned("plugin instances"))?
                .get(id)
                .cloned()
                .ok_or_else(|| {
                    if generation.is_some() {
                        PluginLoaderError::RuntimeUnavailable("plugin generation changed".into())
                    } else {
                        PluginLoaderError::NotFound(id.to_owned())
                    }
                })?;
            if generation.is_some_and(|generation| generation != instance.token) {
                return Err(PluginLoaderError::RuntimeUnavailable(
                    "plugin generation changed".into(),
                ));
            }
            let admission = Arc::clone(&instance.admission)
                .try_acquire_owned()
                .map_err(|_| PluginLoaderError::Overloaded(id.to_owned()))?;
            let now = Instant::now();
            if now >= deadline {
                return Err(PluginLoaderError::QueueTimeout(format!(
                    "plugin `{id}` call already expired"
                )));
            }
            let is_process = instance.kind == PluginRuntimeKind::Process;
            let deadline = if is_process && instance.cold.swap(false, Ordering::AcqRel) {
                deadline.max(now + PROCESS_FIRST_CALL_GRACE)
            } else {
                deadline
            };
            let remaining = deadline - now;
            // Shared with the queued call: the worker sets this right
            // before executing, so a caller-side deadline expiry can be
            // classified as queue shedding vs execution timeout without
            // parsing error strings.
            let started = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let sent = instance.tx.send(WorkerMsg::Call(QueuedCall {
                admission: Some(admission),
                request: bytes,
                timeout: remaining,
                deadline,
                started: Arc::clone(&started),
                respond,
            }));
            (instance, remaining, sent, started)
        };
        sent.map_err(|_| {
            self.remove_failed_worker(id, instance.token);
            PluginLoaderError::Runtime(format!("plugin `{id}` worker is gone"))
        })?;
        Ok(EnqueuedCall {
            instance,
            remaining,
            started,
        })
    }

    /// Synchronous host-service call path for operations that already run on
    /// a blocking control thread. It uses the same worker queue, admission,
    /// deadlines and generation recovery as async plugin calls, but waits on
    /// a standard channel instead of creating a nested Tokio runtime.
    pub fn call_blocking_with_timeout(
        &self,
        id: &str,
        request: &Value,
        timeout: Duration,
    ) -> Result<Value, PluginLoaderError> {
        self.call_blocking_generation_deadline(id, request, Instant::now() + timeout, None)
    }

    fn call_blocking_generation_deadline(
        &self,
        id: &str,
        request: &Value,
        deadline: Instant,
        generation: Option<u64>,
    ) -> Result<Value, PluginLoaderError> {
        let (sender, answer) = std::sync::mpsc::channel();
        let canceled = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let enqueued = self.enqueue_call(
            id,
            request,
            deadline,
            generation,
            CallResponder::Blocking {
                sender,
                canceled: Arc::clone(&canceled),
            },
        )?;
        let response = match answer.recv_timeout(enqueued.remaining) {
            Ok(Ok(response)) => response,
            Ok(Err(error)) => {
                return self.decode_call_error(id, enqueued.instance.token, error);
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                canceled.store(true, Ordering::Release);
                return Err(if enqueued.started.load(Ordering::Acquire) {
                    PluginLoaderError::Timeout(format!("plugin `{id}` call timed out"))
                } else {
                    PluginLoaderError::QueueTimeout(format!(
                        "plugin `{id}` call expired while queued"
                    ))
                });
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                self.remove_failed_worker(id, enqueued.instance.token);
                return Err(PluginLoaderError::Runtime(format!(
                    "plugin `{id}` worker died"
                )));
            }
        };
        self.decode_call_response(id, enqueued.instance.token, response, generation)
    }

    async fn call_generation_deadline(
        &self,
        id: &str,
        request: &Value,
        deadline: Instant,
        generation: Option<u64>,
    ) -> Result<Value, PluginLoaderError> {
        let (respond, answer) = oneshot::channel();
        let enqueued = self.enqueue_call(id, request, deadline, generation, respond.into())?;
        // Async wait: no thread is spent here. A timeout only means this
        // caller's budget expired — the call may still be queued behind
        // earlier work, in which case the worker discards it as expired
        // without ever touching the plugin. It must not retire the
        // generation: under load most timeouts are queue waits, and retiring
        // on them cold-restarts a healthy plugin into the same queue.
        let response = tokio::time::timeout(enqueued.remaining, answer)
            .await
            .map_err(|_| {
                if enqueued.started.load(Ordering::Acquire) {
                    PluginLoaderError::Timeout(format!("plugin `{id}` call timed out"))
                } else {
                    PluginLoaderError::QueueTimeout(format!(
                        "plugin `{id}` call expired while queued"
                    ))
                }
            })?
            .map_err(|_| {
                self.remove_failed_worker(id, enqueued.instance.token);
                PluginLoaderError::Runtime(format!("plugin `{id}` worker died"))
            })?;
        match response {
            Ok(response) => {
                self.decode_call_response(id, enqueued.instance.token, response, generation)
            }
            Err(error) => self.decode_call_error(id, enqueued.instance.token, error),
        }
    }

    fn decode_call_error(
        &self,
        id: &str,
        token: u64,
        error: PluginLoaderError,
    ) -> Result<Value, PluginLoaderError> {
        match error {
            // The worker discarded this request as expired while queued,
            // an execution deadline expired, or a process call timed out
            // and will reclaim its late response on the next call; either
            // way the instance itself is healthy and stays.
            error @ (PluginLoaderError::Timeout(_)
            | PluginLoaderError::QueueTimeout(_)
            | PluginLoaderError::CallRejected(_)) => Err(error),
            error => {
                self.remove_failed_worker(id, token);
                Err(error)
            }
        }
    }

    fn decode_call_response(
        &self,
        id: &str,
        token: u64,
        response: Vec<u8>,
        generation: Option<u64>,
    ) -> Result<Value, PluginLoaderError> {
        // A stopped/replaced worker may still complete an in-flight call.
        // Do not surface its result to a generation-bound caller. This is an
        // instantaneous check, not a lease covering later host side effects.
        if let Some(expected) = generation {
            let instances = self
                .instances
                .read()
                .map_err(|_| lock_poisoned("plugin instances"))?;
            if !instances
                .get(id)
                .is_some_and(|current| current.token == expected)
            {
                return Err(PluginLoaderError::RuntimeUnavailable(
                    "plugin generation changed".into(),
                ));
            }
        }
        match serde_json::from_slice(&response) {
            Ok(response) => Ok(response),
            Err(error) => {
                self.remove_failed_worker(id, token);
                Err(PluginLoaderError::Runtime(format!(
                    "plugin returned invalid JSON: {error}"
                )))
            }
        }
    }

    /// Aggregate admission occupancy, without request payloads or plugin IDs.
    pub fn outstanding_call_count(&self) -> usize {
        recover_rwlock_read(&self.instances, "plugin instances")
            .values()
            .map(|instance| {
                crate::worker::PLUGIN_CALL_CAPACITY
                    .saturating_sub(instance.admission.available_permits())
            })
            .sum()
    }
}
