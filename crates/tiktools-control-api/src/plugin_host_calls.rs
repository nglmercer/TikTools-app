//! Capability-gated plugin → host calls.
//!
//! A process plugin can ask the host to execute one allowlisted RPC on its
//! behalf through the `host.call` reverse channel. This is what lets any user
//! write a replacement remote-control plugin: the plugin owns its listener
//! and protocol, while the host keeps authorization and never exposes a
//! bearer token, a `ControlApi` handle or raw settings.

use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::Duration,
};

use serde_json::{json, Value};
use tiktools_plugin_api::capabilities::HOST_CALL;
use tiktools_plugin_loader::HostCallHandler;
use tokio::runtime::Handle;

use crate::{ControlApi, RemoteCapability, RemoteSession, RequestContext};

const SESSION_LIFETIME: Duration = Duration::from_secs(60);

/// Methods a plugin may ask the host to execute, with the capabilities the
/// synthetic session needs. Some methods need more than the policy capability
/// because `authorize_remote` adds domain checks (e.g. `points.adjust` also
/// requires `points.read`, `workflows.disable` also requires `workflows.read`).
/// Intentionally narrow: no introspection (`rpc.discover`, `rpc.schema`), no
/// `collaboration.*`, no cloud/login, and nothing that needs durable metadata.
const ALLOWED: &[(&str, &[RemoteCapability])] = &[
    ("live.status", &[RemoteCapability::LiveRead]),
    ("live.monitor.status", &[RemoteCapability::LiveRead]),
    ("points.info", &[RemoteCapability::PointsRead]),
    ("points.leaderboard", &[RemoteCapability::PointsRead]),
    ("points.view", &[RemoteCapability::PointsRead]),
    ("workflows.list", &[RemoteCapability::WorkflowsRead]),
    ("workflows.get", &[RemoteCapability::WorkflowsRead]),
    ("automation.list", &[RemoteCapability::AutomationRead]),
    ("automation.get", &[RemoteCapability::AutomationRead]),
    (
        "competitions.summary",
        &[RemoteCapability::CompetitionsRead],
    ),
    (
        "workflows.disable",
        &[
            RemoteCapability::WorkflowsRead,
            RemoteCapability::WorkflowsToggle,
        ],
    ),
    (
        "automation.enable",
        &[
            RemoteCapability::AutomationRead,
            RemoteCapability::AutomationToggle,
        ],
    ),
    (
        "automation.disable",
        &[
            RemoteCapability::AutomationRead,
            RemoteCapability::AutomationToggle,
        ],
    ),
    (
        "points.adjust",
        &[RemoteCapability::PointsRead, RemoteCapability::PointsAdjust],
    ),
];

/// Capabilities required for one host call, or `None` when the method is not
/// in the plugin allowlist.
pub(crate) fn capabilities_for(method: &str) -> Option<&'static [RemoteCapability]> {
    ALLOWED
        .iter()
        .find(|(allowed, _)| *allowed == method)
        .map(|(_, capabilities)| *capabilities)
}

/// Host-provided policy for the reverse channel. Developers pass an explicit
/// allowlist of first-party plugin ids; a plugin can never grant itself these
/// operations by declaring `trust: "trusted"` in its own manifest.
pub struct HostCallPolicy {
    pub first_party_plugin_ids: Vec<String>,
    pub max_params_bytes: usize,
    pub max_result_bytes: usize,
}

impl Default for HostCallPolicy {
    fn default() -> Self {
        Self {
            first_party_plugin_ids: vec!["tiktools.remote-control".to_owned()],
            max_params_bytes: 16 * 1024,
            max_result_bytes: 64 * 1024,
        }
    }
}

struct PluginHostCalls {
    api: Arc<ControlApi>,
    handle: Handle,
    next: AtomicU64,
    policy: HostCallPolicy,
}

impl PluginHostCalls {
    /// Only plugins explicitly allowlisted by the host, published as `tiktools`,
    /// trusted and running as a process may use the privileged host calls.
    fn is_first_party(
        &self,
        plugin_id: &str,
        manifest: &tiktools_plugin_api::PluginManifest,
    ) -> bool {
        use tiktools_plugin_api::{manifest::PluginTrust, PluginRuntimeKind};
        self.policy
            .first_party_plugin_ids
            .iter()
            .any(|id| id == plugin_id)
            && manifest.metadata.publisher.as_deref() == Some("tiktools")
            && manifest.trust == PluginTrust::Trusted
            && manifest.runtime == PluginRuntimeKind::Process
    }
}

impl HostCallHandler for PluginHostCalls {
    fn call(&self, plugin_id: &str, method: &str, params: Value) -> Result<Value, String> {
        // Trust the host's catalog, never the plugin's own declarations.
        let discovered = self
            .api
            .core()
            .plugins
            .get(plugin_id)
            .ok_or_else(|| "plugin is not in the host catalog".to_owned())?;
        self.api
            .core()
            .capabilities
            .require_capability(&discovered.manifest, HOST_CALL)
            .map_err(|error| error.to_string())?;

        // Privileged operations are first-party only. Declaring `host.call`
        // (or even `trust: trusted`) in a plugin's own manifest is NOT enough:
        // the host's explicit allowlist and publisher identity decide.
        let privileged = method.starts_with("remote.")
            || method.starts_with("cloud.login.")
            || method == "cloud.status";
        if privileged && !self.is_first_party(plugin_id, &discovered.manifest) {
            return Err(format!(
                "host call `{method}` is restricted to first-party plugins"
            ));
        }

        let params_bytes = serde_json::to_vec(&params)
            .map(|value| value.len())
            .unwrap_or(usize::MAX);
        if params_bytes > self.policy.max_params_bytes {
            return Err("host call params are too large".to_owned());
        }

        // Native file selection is host UI. A plugin reaches it only through this
        // narrow branch, gated by the `media.pick` capability, and receives the
        // chosen path and nothing else.
        if method == "media.pick" {
            self.api
                .core()
                .capabilities
                .require_capability(
                    &discovered.manifest,
                    tiktools_plugin_api::CAPABILITY_MEDIA_PICK,
                )
                .map_err(|error| error.to_string())?;
            let options: tiktools_plugin_api::MediaPickerOptions =
                serde_json::from_value(params)
                    .map_err(|error| format!("invalid media picker options: {error}"))?;
            let picked = self
                .handle
                .block_on(self.api.core().media.open_picker(options))
                .map_err(|error| error.to_string())?;
            return Ok(serde_json::json!({
                "path": picked.map(|path| path.display().to_string()),
            }));
        }

        // Login-code operations are intentionally NOT exposed through the
        // generic remote-policy path (all `cloud.login.*` are RemotePolicy::
        // Deny). A plugin that displays a relayed code needs to hand the code
        // back to the host; it calls this narrow, direct branch instead. The
        // host keeps the Cloud session and the code is never stored by the
        // plugin. No bearer token or ControlApi crosses the boundary.
        #[cfg(feature = "cloud-auth")]
        match method {
            "cloud.login.code.submit" => {
                let code = params
                    .get("code")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| "code is required".to_owned())?;
                if code.is_empty() || code.len() > 16 || !code.bytes().all(|b| b.is_ascii_digit()) {
                    return Err("invalid login code".to_owned());
                }
                let operation = params
                    .get("operationId")
                    .and_then(serde_json::Value::as_str)
                    .filter(|value| !value.is_empty() && value.len() <= 256)
                    .map(str::to_owned);
                return self
                    .handle
                    .block_on(
                        self.api
                            .core()
                            .cloud_redeem_login_code(operation.as_deref(), code),
                    )
                    .map(|status| serde_json::to_value(status).unwrap_or(Value::Null))
                    .map_err(|error| error.to_string());
            }
            "cloud.login.code.resend" => {
                let operation = params
                    .get("operationId")
                    .and_then(serde_json::Value::as_str)
                    .filter(|value| !value.is_empty() && value.len() <= 256)
                    .map(str::to_owned);
                return self
                    .handle
                    .block_on(self.api.core().cloud_relay_login_code(operation.as_deref()))
                    .map(|status| serde_json::to_value(status).unwrap_or(Value::Null))
                    .map_err(|error| error.to_string());
            }
            "cloud.status" => {
                return self
                    .handle
                    .block_on(self.api.core().cloud_status())
                    .map(|status| serde_json::to_value(status).unwrap_or(Value::Null))
                    .map_err(|error| error.to_string());
            }
            // Pairing/grants are host-confirmed: the plugin can only list and
            // request, never self-approve. Revocation goes through the host's
            // owner-audited core method with a host-owned reason.
            // Team operations for the Remote control page. Each one forwards the
            // plugin's parameters to the same core method the control API uses; the
            // host keeps every token, and the plugin only sees the answers.
            "remote.host.status" => {
                let core = self.api.core();
                return serde_json::to_value(core.teams_host_status())
                    .map_err(|error| error.to_string());
            }
            "remote.host.start" => {
                let core = self.api.core();
                return self
                    .handle
                    .block_on(core.teams_host_start())
                    .map(|value| serde_json::to_value(value).unwrap_or(Value::Null))
                    .map_err(|error| error.to_string());
            }
            "remote.host.stop" => {
                let core = self.api.core();
                return serde_json::to_value(core.teams_host_stop())
                    .map_err(|error| error.to_string());
            }
            "remote.teams.list" => {
                let core = self.api.core();
                return self
                    .handle
                    .block_on(core.teams_hosts())
                    .map(|value| serde_json::to_value(value).unwrap_or(Value::Null))
                    .map_err(|error| error.to_string());
            }
            "remote.team.create" => {
                let request: tiktools_core::cloud_teams::TeamCreateParams =
                    serde_json::from_value(params).map_err(|error| error.to_string())?;
                let core = self.api.core();
                return self
                    .handle
                    .block_on(core.teams_host_create(request))
                    .map(|value| serde_json::to_value(value).unwrap_or(Value::Null))
                    .map_err(|error| error.to_string());
            }
            "remote.device.enroll" => {
                let request: tiktools_core::cloud_teams::TeamEnrollParams =
                    serde_json::from_value(params).map_err(|error| error.to_string())?;
                let core = self.api.core();
                return self
                    .handle
                    .block_on(core.teams_device_enroll(request))
                    .map(|value| serde_json::to_value(value).unwrap_or(Value::Null))
                    .map_err(|error| error.to_string());
            }
            "remote.invitation.create" => {
                let request: tiktools_core::cloud_teams::TeamInvitationCreateParams =
                    serde_json::from_value(params).map_err(|error| error.to_string())?;
                let core = self.api.core();
                return self
                    .handle
                    .block_on(core.teams_invitation_create(request))
                    .map(|value| serde_json::to_value(value).unwrap_or(Value::Null))
                    .map_err(|error| error.to_string());
            }
            "remote.request.list" => {
                let host_id = params
                    .get("hostId")
                    .and_then(serde_json::Value::as_str)
                    .filter(|value| !value.is_empty() && value.len() <= 128)
                    .ok_or_else(|| "hostId is required".to_owned())?
                    .to_owned();
                let core = self.api.core();
                return self
                    .handle
                    .block_on(core.teams_requests(host_id))
                    .map(|value| serde_json::to_value(value).unwrap_or(Value::Null))
                    .map_err(|error| error.to_string());
            }
            "remote.request.decide" => {
                let request: tiktools_core::cloud_teams::TeamDecisionParams =
                    serde_json::from_value(params).map_err(|error| error.to_string())?;
                let core = self.api.core();
                return self
                    .handle
                    .block_on(core.teams_request_decide(request))
                    .map_err(|error| error.to_string());
            }
            "remote.command.run" => {
                let request: tiktools_core::cloud_teams::CommandRunParams =
                    serde_json::from_value(params).map_err(|error| error.to_string())?;
                let core = self.api.core();
                return self
                    .handle
                    .block_on(core.teams_command_run(request))
                    .map(|value| serde_json::to_value(value).unwrap_or(Value::Null))
                    .map_err(|error| error.to_string());
            }
            "remote.pair.list" => {
                let host_id = params
                    .get("hostId")
                    .and_then(serde_json::Value::as_str)
                    .filter(|value| !value.is_empty() && value.len() <= 128)
                    .ok_or_else(|| "hostId is required".to_owned())?
                    .to_owned();
                return self
                    .handle
                    .block_on(self.api.core().teams_sessions(host_id))
                    .map(|value| serde_json::to_value(value).unwrap_or(Value::Null))
                    .map_err(|error| error.to_string());
            }
            "remote.grant.list" => {
                let host_id = params
                    .get("hostId")
                    .and_then(serde_json::Value::as_str)
                    .filter(|value| !value.is_empty() && value.len() <= 128)
                    .ok_or_else(|| "hostId is required".to_owned())?
                    .to_owned();
                return self
                    .handle
                    .block_on(self.api.core().teams_grants(host_id))
                    .map(|value| serde_json::to_value(value).unwrap_or(Value::Null))
                    .map_err(|error| error.to_string());
            }
            "remote.grant.revoke" => {
                let grant_id = params
                    .get("grantId")
                    .and_then(serde_json::Value::as_str)
                    .filter(|value| !value.is_empty() && value.len() <= 128)
                    .ok_or_else(|| "grantId is required".to_owned())?
                    .to_owned();
                let host_id = params
                    .get("hostId")
                    .and_then(serde_json::Value::as_str)
                    .filter(|value| !value.is_empty() && value.len() <= 128)
                    .ok_or_else(|| "hostId is required".to_owned())?
                    .to_owned();
                let expected_revision = params
                    .get("revision")
                    .and_then(serde_json::Value::as_i64)
                    .ok_or_else(|| "revision is required".to_owned())?;
                return self
                    .handle
                    .block_on(self.api.core().teams_grant_revoke(
                        tiktools_core::cloud_teams::TeamGrantRevokeParams {
                            host_id,
                            grant_id,
                            expected_revision,
                        },
                    ))
                    .map(|value| serde_json::to_value(value).unwrap_or(Value::Null))
                    .map_err(|error| error.to_string());
            }
            // The host mints a short-lived controller relay ticket with its
            // own Cloud session. The plugin never sees a bearer token; the
            // ticket alone authenticates its WSS connection to the backend.
            "remote.controller.ticket" => {
                let host_id = params
                    .get("hostId")
                    .and_then(serde_json::Value::as_str)
                    .filter(|value| !value.is_empty() && value.len() <= 128)
                    .ok_or_else(|| "hostId is required".to_owned())?
                    .to_owned();
                let device_id = params
                    .get("deviceId")
                    .and_then(serde_json::Value::as_str)
                    .filter(|value| !value.is_empty() && value.len() <= 128)
                    .ok_or_else(|| "deviceId is required".to_owned())?
                    .to_owned();
                let core = self.api.core();
                let issued = self.handle.block_on(core.teams_api().issue_ticket_as(
                    core.cloud_auth(),
                    "controller",
                    &host_id,
                    &device_id,
                ));
                let ticket = issued.map_err(|error| error.to_string())?;
                return Ok(serde_json::json!({"ticket": ticket}));
            }
            "remote.command.dispatch" => {
                // The plugin supplies only a command id, operation and args.
                // Expiry, policy revision and identity are host-owned, so a
                // plugin can never forge a controller's authorization.
                let command_id = params
                    .get("commandId")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| "commandId is required".to_owned())?;
                if command_id.is_empty() || command_id.len() > 128 {
                    return Err("invalid commandId".to_owned());
                }
                let operation = params
                    .get("operation")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| "operation is required".to_owned())?;
                if !matches!(
                    operation,
                    "live.status"
                        | "workflow.list"
                        | "workflow.get"
                        | "automation.list"
                        | "automation.get"
                        | "competition.list"
                        | "points.info"
                        | "points.leaderboard"
                ) {
                    return Err(format!("remote operation `{operation}` is not allowed"));
                }
                let args = params.get("args").cloned().unwrap_or(serde_json::json!({}));
                if !args.is_object() {
                    return Err("args must be an object".to_owned());
                }
                let raw = json!({
                    "jsonrpc": "2.0",
                    "id": command_id,
                    "method": operation,
                    "params": args,
                });
                let capability = if operation.starts_with("points.") {
                    RemoteCapability::PointsRead
                } else if operation.starts_with("workflow.") {
                    RemoteCapability::WorkflowsRead
                } else if operation.starts_with("automation.") {
                    RemoteCapability::AutomationRead
                } else if operation.starts_with("competition.") {
                    RemoteCapability::CompetitionsRead
                } else {
                    RemoteCapability::LiveRead
                };
                let session = RemoteSession::new(
                    plugin_id.to_owned(),
                    format!("plugin:{plugin_id}:remote:{command_id}"),
                    [capability],
                    SESSION_LIFETIME,
                )
                .map_err(|error| error.to_string())?;
                let response = self.handle.block_on(
                    self.api
                        .execute_value_with_context(&RequestContext::Remote(session), &raw),
                );
                return match response.error {
                    Some(error) => Err(format!("{}: {}", error.code, error.message)),
                    None => Ok(serde_json::json!({
                        "commandId": command_id,
                        "status": "ok",
                        "result": response.result.unwrap_or(Value::Null),
                    })),
                };
            }
            _ => {}
        }

        let capabilities = capabilities_for(method)
            .ok_or_else(|| format!("host call `{method}` is not allowed"))?;

        // A fresh, narrow, time-limited session per call. `new` deliberately
        // carries no Authorization and no user grant: a plugin must never
        // inherit a controller's session or be able to mint durable commands.
        let sequence = self.next.fetch_add(1, Ordering::Relaxed);
        let session = RemoteSession::new(
            plugin_id.to_owned(),
            format!("plugin:{plugin_id}:{sequence}"),
            capabilities.iter().copied(),
            SESSION_LIFETIME,
        )
        .map_err(|error| error.to_string())?;
        let context = RequestContext::Remote(session);
        // Plugin-supplied `meta` is dropped: identity comes only from the
        // session above, so a plugin cannot forge command provenance.
        let raw = json!({
            "jsonrpc": "2.0",
            "id": sequence,
            "method": method,
            "params": params,
        });
        let response = self
            .handle
            .block_on(self.api.execute_value_with_context(&context, &raw));
        match response.error {
            Some(error) => Err(format!("{}: {}", error.code, error.message)),
            None => Ok(response.result.unwrap_or(Value::Null)),
        }
    }
}

impl ControlApi {
    /// Install the reverse-call sink. Must be called before plugins that use
    /// `host.call` are started; plugins already running keep their previous
    /// (ungranted) handler.
    pub fn install_plugin_host_calls(self: &Arc<Self>, handle: Handle) {
        self.install_plugin_host_calls_with_policy(handle, HostCallPolicy::default());
    }

    /// Install with an explicit host-controlled policy (e.g. a different
    /// first-party plugin allowlist for a custom build).
    pub fn install_plugin_host_calls_with_policy(
        self: &Arc<Self>,
        handle: Handle,
        policy: HostCallPolicy,
    ) {
        let handler = Arc::new(PluginHostCalls {
            api: Arc::clone(self),
            handle,
            next: AtomicU64::new(1),
            policy,
        });
        self.core().plugins.set_host_call_handler(handler);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_call_allowlist_excludes_introspection_and_collaboration() {
        assert!(ALLOWED.iter().any(|(method, _)| *method == "live.status"));
        assert!(ALLOWED.iter().any(|(method, _)| *method == "points.adjust"));
        for forbidden in [
            "rpc.discover",
            "rpc.schema",
            "collaboration.hello",
            "collaboration.subscribe",
            "cloud.login.begin",
            "plugins.settings.get",
        ] {
            assert!(
                !ALLOWED.iter().any(|(method, _)| *method == forbidden),
                "{forbidden} must not be callable by a plugin"
            );
        }
    }

    #[test]
    fn domain_checks_get_the_capabilities_they_require() {
        // `authorize_remote` requires these extra capabilities in addition to
        // the method's own remote policy; without them the call is denied.
        let adjust = capabilities_for("points.adjust").unwrap();
        assert!(adjust.contains(&RemoteCapability::PointsRead));
        assert!(adjust.contains(&RemoteCapability::PointsAdjust));

        let disable = capabilities_for("workflows.disable").unwrap();
        assert!(disable.contains(&RemoteCapability::WorkflowsRead));
        assert!(disable.contains(&RemoteCapability::WorkflowsToggle));

        for method in ["automation.enable", "automation.disable"] {
            let caps = capabilities_for(method).unwrap();
            assert!(caps.contains(&RemoteCapability::AutomationRead));
            assert!(caps.contains(&RemoteCapability::AutomationToggle));
        }

        // plugins.list has no remote policy; it must stay out of the allowlist.
        assert!(capabilities_for("plugins.list").is_none());
    }

    /// A throwaway data directory with one process plugin per entry of
    /// `plugins` (`id`, extra manifest fields), already scanned into the host
    /// catalog, plus a runtime to drive the blocking `call` from outside.
    struct HostCallFixture {
        calls: PluginHostCalls,
        runtime: tokio::runtime::Runtime,
        root: std::path::PathBuf,
    }

    impl HostCallFixture {
        fn new(prefix: &str, plugins: &[(&str, Value)]) -> Self {
            struct Emitter;
            impl tiktools_core::HostEmitter for Emitter {
                fn emit(&self, _: tiktools_core::ipc::messages::HostMessage) {}
            }
            let root = std::env::temp_dir().join(format!(
                "{prefix}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            let paths = tiktools_core::paths::AppPaths {
                data: root.join("data"),
                plugins: root.join("plugins"),
                plugin_data: root.join("plugin-data"),
                builtin_plugins: root.join("builtins"),
                development_plugins: None,
                logs: root.join("logs"),
                temp: root.join("temp"),
                root: root.clone(),
            };
            paths.ensure_directories().unwrap();
            for (id, extra) in plugins {
                let directory = paths.plugins.join(id);
                std::fs::create_dir_all(&directory).unwrap();
                let mut manifest = json!({
                    "schemaVersion": 2,
                    "id": id,
                    "name": id,
                    "version": "1.0.0",
                    "runtime": "process",
                    "entry": "entry.js",
                });
                for (key, value) in extra.as_object().unwrap() {
                    manifest[key] = value.clone();
                }
                std::fs::write(directory.join("plugin.json"), manifest.to_string()).unwrap();
                std::fs::write(directory.join("entry.js"), b"").unwrap();
            }
            tiktools_tls::ensure_default_crypto_provider();
            let core = Arc::new(tiktools_core::AppCore::with_paths(
                Arc::new(Emitter),
                Arc::new(tiktools_core::NoopMediaHost),
                paths,
            ));
            core.plugins.scan().unwrap();
            for (id, _) in plugins {
                assert!(core.plugins.get(id).is_some(), "{id} must be cataloged");
            }
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            let calls = PluginHostCalls {
                api: Arc::new(ControlApi::new(core)),
                handle: runtime.handle().clone(),
                next: AtomicU64::new(1),
                policy: HostCallPolicy::default(),
            };
            Self {
                calls,
                runtime,
                root,
            }
        }

        fn call(&self, plugin_id: &str, method: &str, params: Value) -> Result<Value, String> {
            self.calls.call(plugin_id, method, params)
        }
    }

    impl Drop for HostCallFixture {
        fn drop(&mut self) {
            let _ = &self.runtime;
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    fn host_call_plugins() -> Vec<(&'static str, Value)> {
        vec![
            // Declares `host.call` but is not first-party.
            ("third.party", json!({"capabilities": ["host.call"]})),
            // Same manifest, explicitly named by the host policy and published as tiktools.
            (
                "tiktools.remote-control",
                json!({
                    "capabilities": ["host.call"],
                    "publisher": "tiktools",
                    "trust": "trusted",
                }),
            ),
            // Never declared `host.call`.
            ("no.host.call", json!({"capabilities": []})),
        ]
    }

    fn oversized_params() -> Value {
        json!({"blob": "x".repeat(16 * 1024 + 1)})
    }

    const NOT_IN_CATALOG: &str = "plugin is not in the host catalog";
    const TOO_LARGE: &str = "host call params are too large";

    #[test]
    fn host_call_rejects_a_plugin_missing_from_the_catalog_before_anything_else() {
        let fixture = HostCallFixture::new("host-call-catalog", &host_call_plugins());
        // The method is privileged, unknown and oversized at once: the catalog
        // lookup is the first check, so it is the one that is reported.
        let result = fixture.call("ghost.plugin", "remote.nope", oversized_params());
        assert_eq!(result, Err(NOT_IN_CATALOG.to_owned()));
    }

    #[test]
    fn host_call_requires_the_host_call_capability_before_the_privilege_check() {
        let fixture = HostCallFixture::new("host-call-capability", &host_call_plugins());
        // Privileged and oversized as well, but `host.call` is checked first.
        let result = fixture.call("no.host.call", "remote.host.status", oversized_params());
        let error = result.unwrap_err();
        assert!(error.contains("host.call"), "unexpected error: {error}");
        assert_ne!(error, TOO_LARGE);
        assert!(!error.contains("first-party"), "unexpected error: {error}");
    }

    #[test]
    fn host_call_restricts_privileged_methods_before_the_size_limit() {
        let fixture = HostCallFixture::new("host-call-privilege", &host_call_plugins());
        for method in [
            "remote.host.status",
            "cloud.login.code.submit",
            "cloud.status",
        ] {
            let expected = Err(format!(
                "host call `{method}` is restricted to first-party plugins"
            ));
            assert_eq!(
                fixture.call("third.party", method, json!({})),
                expected,
                "small params, {method}"
            );
            // Two violations at once: the privilege check wins over the size limit.
            assert_eq!(
                fixture.call("third.party", method, oversized_params()),
                expected,
                "oversized params, {method}"
            );
        }
    }

    #[test]
    fn host_call_enforces_the_params_size_limit_before_method_routing() {
        let fixture = HostCallFixture::new("host-call-size", &host_call_plugins());
        for plugin in ["third.party", "tiktools.remote-control"] {
            for method in ["live.status", "media.pick", "not.a.method"] {
                assert_eq!(
                    fixture.call(plugin, method, oversized_params()),
                    Err(TOO_LARGE.to_owned()),
                    "{plugin} calling {method}"
                );
            }
        }
        assert_eq!(
            fixture.call("tiktools.remote-control", "remote.nope", oversized_params()),
            Err(TOO_LARGE.to_owned()),
            "first-party passes the privilege check, then hits the size limit"
        );
        // A request exactly at the limit is not oversized.
        let limit = HostCallPolicy::default().max_params_bytes;
        let overhead = serde_json::to_vec(&json!({"blob": ""})).unwrap().len();
        let at_limit = json!({"blob": "x".repeat(limit - overhead)});
        assert_eq!(serde_json::to_vec(&at_limit).unwrap().len(), limit);
        assert_eq!(
            fixture.call("third.party", "not.a.method", at_limit),
            Err("host call `not.a.method` is not allowed".to_owned())
        );
    }

    #[test]
    fn host_call_gates_media_pick_on_its_own_capability_before_the_allowlist() {
        let fixture = HostCallFixture::new("host-call-media", &host_call_plugins());
        // `media.pick` is not in the allowlist; the dedicated branch answers
        // it, and without the capability the error is the capability error,
        // not "not allowed".
        let error = fixture
            .call("third.party", "media.pick", json!({}))
            .unwrap_err();
        assert!(error.contains("media.pick"), "unexpected error: {error}");
        assert!(
            !error.contains("is not allowed"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn host_call_rejects_methods_outside_the_allowlist_and_first_party_status_is_not_enough() {
        let fixture = HostCallFixture::new("host-call-allowlist", &host_call_plugins());
        for method in [
            "rpc.discover",
            "plugins.list",
            "collaboration.hello",
            "remote.nope",
        ] {
            assert_eq!(
                fixture.call("tiktools.remote-control", method, json!({})),
                Err(format!("host call `{method}` is not allowed")),
                "{method}"
            );
        }
        assert_eq!(
            fixture.call("third.party", "rpc.discover", json!({})),
            Err("host call `rpc.discover` is not allowed".to_owned())
        );
    }

    #[test]
    fn host_call_dispatches_an_allowlisted_method_through_a_narrow_session() {
        let fixture = HostCallFixture::new("host-call-dispatch", &host_call_plugins());
        let status = fixture
            .call("third.party", "live.status", json!({}))
            .expect("live.status is allowlisted for every plugin that declares host.call");
        assert!(status.is_object(), "unexpected status: {status}");
        // Each call uses a fresh session; the sequence advances once per dispatch.
        fixture
            .call("third.party", "live.status", json!({}))
            .unwrap();
        assert_eq!(fixture.calls.next.load(Ordering::Relaxed), 3);
    }

    #[test]
    fn default_policy_names_the_first_party_plugin() {
        let policy = HostCallPolicy::default();
        assert_eq!(policy.first_party_plugin_ids, ["tiktools.remote-control"]);
        assert_eq!(policy.max_params_bytes, 16 * 1024);
        assert_eq!(policy.max_result_bytes, 64 * 1024);
    }
}
