use std::{collections::BTreeMap, sync::Arc};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
pub use tiktools_core::control::{
    PluginActionOutcome, PluginConnectionResult, PluginInstallResult, PluginProvisionResult,
    PluginRescanResult, PluginUiStyles, TokenImportResult,
};
use tiktools_core::AppCore;

use crate::{
    error::ApiError,
    modules::{Empty, OkResult},
    router::ControlRouter,
};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PluginIdParams {
    pub plugin_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PluginTokenImportParams {
    pub plugin_id: String,
    #[serde(default = "default_import_mode")]
    pub mode: String,
    #[serde(default)]
    pub candidate_id: Option<String>,
}
fn default_import_mode() -> String {
    "file".to_owned()
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PluginListResult {
    pub plugins: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PluginResult {
    pub plugin: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PluginUninstallParams {
    pub plugin_id: String,
    #[serde(default)]
    pub purge_data: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PluginInstallParams {
    pub path: String,
    #[serde(default)]
    pub replace_existing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PluginOptionsParams {
    pub source: String,
    /// Bypass the option cache for one read (manual Refresh, post-mutation
    /// re-read). Defaults to false: normal reads stay cached.
    #[serde(default)]
    pub refresh: bool,
    /// Requesting plugin id. When present, the host verifies the option
    /// source owner matches before resolving (plugin UI broker scoping).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin_id: Option<String>,
    /// Optional form context (flat scalars) rendered into the source's
    /// declared `params` templates. Bounded to 2 KiB serialized.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PluginOptionsResult {
    pub source: String,
    pub options: Vec<Value>,
    pub selected: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PluginProvisionParams {
    pub plugin_id: String,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PluginInstallSetParams {
    pub plugin_id: String,
    pub installed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PluginActionParams {
    pub action_type: String,
    #[serde(default)]
    pub config: BTreeMap<String, Value>,
    /// Dry run by default; `live: true` performs the real execution.
    #[serde(default)]
    pub live: bool,
    /// Requesting plugin id. When present, the host verifies the action
    /// owner matches before executing (plugin UI broker scoping).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin_id: Option<String>,
}

/// Validated UI asset root for trusted local transport adapters, not a file API.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PluginUiAssetsResult {
    pub plugin_id: String,
    pub asset_root: String,
    pub entry_file: String,
    pub page_ids: Vec<String>,
    /// Install-time compiled-artifact cache (`__tiktools/sfc/**`, scoped
    /// stylesheets). Local transports serve host resources from here; the
    /// desktop asset server resolves the same directory through core.
    #[serde(default)]
    pub style_cache: String,
}

pub fn register(router: &mut ControlRouter) {
    router.register_typed::<PluginIdParams, PluginUiAssetsResult, _, _>(
        "plugins.ui.assets",
        "Validated plugin UI assets for local transports",
        false,
        |core: Arc<AppCore>, params: PluginIdParams| async move {
            crate::modules::blocking_task("plugins.ui.assets", move || {
                let assets = core
                    .plugin_ui_assets(&params.plugin_id)
                    .map_err(ApiError::from)?;
                let directory = std::fs::canonicalize(&assets.directory).map_err(|_| {
                    ApiError::capability_unavailable("plugin directory is unavailable")
                })?;
                let root = std::fs::canonicalize(&assets.asset_root).map_err(|_| {
                    ApiError::capability_unavailable("plugin UI must be built first")
                })?;
                if !root.starts_with(directory) {
                    return Err(ApiError::invalid_params(
                        "plugin UI asset root escapes its package",
                    ));
                }
                Ok(PluginUiAssetsResult {
                    plugin_id: assets.id,
                    asset_root: root.to_string_lossy().into_owned(),
                    entry_file: assets.entry_file,
                    page_ids: assets.page_ids,
                    style_cache: assets.style_cache.to_string_lossy().into_owned(),
                })
            })
            .await?
        },
    );
    router.register_typed::<PluginIdParams, PluginUiStyles, _, _>(
        "plugins.ui.styles",
        "Validated scoped stylesheet artifact for a host-rendered declarative plugin page",
        false,
        |core: Arc<AppCore>, params: PluginIdParams| async move {
            crate::modules::blocking_task("plugins.ui.styles", move || {
                core.plugin_ui_styles(&params.plugin_id)
            })
            .await?
            .map_err(|error| ApiError::from(error).scoped_not_found("plugin_not_found"))
        },
    );
    router.register_typed::<Empty, PluginListResult, _, _>(
        "plugins.list",
        "Safe plugin summaries (never includes settings values)",
        false,
        |core: Arc<AppCore>, _params: Empty| async move {
            Ok::<PluginListResult, ApiError>(PluginListResult {
                plugins: core.plugin_list(),
            })
        },
    );
    router.register_typed::<PluginIdParams, PluginResult, _, _>(
        "plugins.get",
        "One plugin summary by id",
        false,
        |core: Arc<AppCore>, params: PluginIdParams| async move {
            core.plugin_get(&params.plugin_id)
                .map(|plugin| PluginResult { plugin })
                .map_err(|error| ApiError::from(error).scoped_not_found("plugin_not_found"))
        },
    );
    router.register_typed::<Empty, PluginRescanResult, _, _>(
        "plugins.rescan",
        "Re-reads plugin manifests from disk and refreshes the derived pages and behavior snapshot",
        true,
        |core: Arc<AppCore>, _params: Empty| async move {
            // Discovery walks plugin directories, so keep it off Tokio workers.
            crate::modules::blocking_task("plugins.rescan", move || core.plugin_rescan())
                .await?
                .map_err(ApiError::from)
        },
    );
    router.register_typed::<PluginIdParams, PluginRescanResult, _, _>(
        "plugins.restart",
        "Rescans manifests and restarts one plugin runtime without restarting the app",
        true,
        |core: Arc<AppCore>, params: PluginIdParams| async move {
            crate::modules::blocking_task("plugins.restart", move || {
                core.plugin_restart(&params.plugin_id)
            })
            .await?
            .map_err(ApiError::from)
        },
    );
    router.register_typed::<PluginIdParams, OkResult, _, _>(
        "plugins.ui-changed",
        "Publishes plugin.ui-changed so open webview frames reload rebuilt UI assets (dev-loop hook)",
        true,
        |core: Arc<AppCore>, params: PluginIdParams| async move {
            crate::modules::blocking_task("plugins.ui-changed", move || {
                core.plugin_notify_ui_changed(&params.plugin_id)
            })
            .await?
            .map(|()| OkResult::ok())
            .map_err(ApiError::from)
        },
    );
    router.register_typed::<PluginInstallParams, PluginInstallResult, _, _>(
        "plugins.install",
        "Installs a .plugin archive (identity comes from plugin.json)",
        true,
        |core: Arc<AppCore>, params: PluginInstallParams| async move {
            // Archive extraction + filesystem writes stay off Tokio workers.
            crate::modules::blocking_task("plugins.install", move || {
                core.plugin_install(&params.path, params.replace_existing)
            })
            .await?
            .map_err(ApiError::from)
        },
    );
    router.register_typed::<PluginUninstallParams, OkResult, _, _>(
        "plugins.uninstall",
        "Removes a user-installed plugin package, its retained versions, and optionally its data",
        true,
        |core: Arc<AppCore>, params: PluginUninstallParams| async move {
            // Recursive removal stays off Tokio workers.
            crate::modules::blocking_task("plugins.uninstall", move || {
                core.plugin_uninstall(&params.plugin_id, params.purge_data)
            })
            .await?
            .map(|()| OkResult::ok())
            .map_err(|error| ApiError::from(error).scoped_not_found("plugin_not_found"))
        },
    );
    router.register_typed::<PluginIdParams, OkResult, _, _>(
        "plugins.enable",
        "Marks a plugin installed+enabled and starts its runtime",
        true,
        |core: Arc<AppCore>, params: PluginIdParams| async move {
            // Process spawn + handshake can take tens of seconds for large
            // binaries; keep it off Tokio workers.
            crate::modules::blocking_task("plugins.enable", move || {
                core.plugin_set_enabled(&params.plugin_id, true)
            })
            .await?
            .map(|()| OkResult::ok())
            .map_err(|error| ApiError::from(error).scoped_not_found("plugin_not_found"))
        },
    );
    router.register_typed::<PluginIdParams, OkResult, _, _>(
        "plugins.disable",
        "Stops a plugin runtime and marks it disabled",
        true,
        |core: Arc<AppCore>, params: PluginIdParams| async move {
            crate::modules::blocking_task("plugins.disable", move || {
                core.plugin_set_enabled(&params.plugin_id, false)
            })
            .await?
            .map(|()| OkResult::ok())
            .map_err(|error| ApiError::from(error).scoped_not_found("plugin_not_found"))
        },
    );
    router.register_typed::<PluginIdParams, OkResult, _, _>(
        "plugins.start",
        "Starts a plugin runtime without changing persisted state",
        true,
        |core: Arc<AppCore>, params: PluginIdParams| async move {
            crate::modules::blocking_task("plugins.start", move || {
                core.plugin_start(&params.plugin_id)
            })
            .await?
            .map(|()| OkResult::ok())
            .map_err(|error| ApiError::from(error).scoped_not_found("plugin_not_found"))
        },
    );
    router.register_typed::<PluginIdParams, OkResult, _, _>(
        "plugins.stop",
        "Stops a plugin runtime without changing persisted state",
        true,
        |core: Arc<AppCore>, params: PluginIdParams| async move {
            crate::modules::blocking_task("plugins.stop", move || {
                core.plugin_stop(&params.plugin_id)
            })
            .await?
            .map(|()| OkResult::ok())
            .map_err(|error| ApiError::from(error).scoped_not_found("plugin_not_found"))
        },
    );
    router.register_typed::<PluginIdParams, PluginConnectionResult, _, _>(
        "plugins.health",
        "Probes a plugin health endpoint (schema v3 http.health)",
        false,
        |core: Arc<AppCore>, params: PluginIdParams| async move {
            core.plugin_connection_check(&params.plugin_id)
                .await
                .map_err(|error| ApiError::from(error).scoped_not_found("plugin_not_found"))
        },
    );
    router.register_typed::<Empty, Value, _, _>(
        "plugins.diagnostics",
        "In-memory plugin runtime diagnostics: last event, poll drops, hotkey sync state",
        false,
        |core: Arc<AppCore>, _params: Empty| async move {
            Ok::<Value, ApiError>(core.plugin_diagnostics())
        },
    );
    router.register_typed::<PluginOptionsParams, PluginOptionsResult, _, _>(
        "plugins.options",
        "Resolves action-type/field option documents",
        false,
        |core: Arc<AppCore>, params: PluginOptionsParams| async move {
            if let Some(context) = params.context.as_ref() {
                let size = serde_json::to_string(context)
                    .map(|encoded| encoded.len())
                    .unwrap_or(usize::MAX);
                if !context.is_object() || size > 2048 {
                    return Err(ApiError::invalid_params(
                        "option context must be an object of at most 2048 bytes",
                    ));
                }
            }
            let outcome = match params.plugin_id.as_deref() {
                Some(requesting) => {
                    core.plugin_action_options_scoped(
                        requesting,
                        &params.source,
                        params.refresh,
                        params.context.as_ref(),
                    )
                    .await
                }
                None => {
                    core.plugin_action_options(
                        &params.source,
                        params.refresh,
                        params.context.as_ref(),
                    )
                    .await
                }
            };
            outcome
                .map(|(options, selected)| PluginOptionsResult {
                    source: params.source,
                    options,
                    selected,
                })
                .map_err(ApiError::from)
        },
    );
    router.register_typed::<PluginActionParams, PluginActionOutcome, _, _>(
        "plugins.action.execute",
        "Executes one plugin action (dry run unless live is true)",
        true,
        |core: Arc<AppCore>, params: PluginActionParams| async move {
            let live = params.live;
            let outcome = match params.plugin_id.as_deref() {
                Some(requesting) => {
                    core.plugin_action_execute_scoped(
                        requesting,
                        &params.action_type,
                        params.config,
                        live,
                    )
                    .await
                }
                None => {
                    core.plugin_action_execute(&params.action_type, params.config, live)
                        .await
                }
            };
            outcome.map_err(ApiError::from)
        },
    );
    router.register_typed::<PluginTokenImportParams, TokenImportResult, _, _>(
        "plugins.token.import",
        "Imports a secret token from a user-selected local configuration via the native picker",
        true,
        |core: Arc<AppCore>, params: PluginTokenImportParams| async move {
            core.plugin_token_setup(
                &params.plugin_id,
                &params.mode,
                params.candidate_id.as_deref(),
            )
            .await
            .map_err(|error| ApiError::from(error).scoped_not_found("plugin_not_found"))
        },
    );
    router.register_typed::<PluginProvisionParams, PluginProvisionResult, _, _>(
        "plugins.token.provision",
        "Mints an API token via the plugin provisioning flow (password is used once, never stored)",
        true,
        |core: Arc<AppCore>, params: PluginProvisionParams| async move {
            core.plugin_token_provision(&params.plugin_id, &params.username, &params.password)
                .await
                .map_err(|error| ApiError::from(error).scoped_not_found("plugin_not_found"))
        },
    );
    router.register_typed::<PluginInstallSetParams, OkResult, _, _>(
        "plugins.install.set",
        "Logical installed-state toggle (never touches the filesystem)",
        true,
        |core: Arc<AppCore>, params: PluginInstallSetParams| async move {
            crate::modules::blocking_task("plugins.install.set", move || {
                core.plugin_set_installed(&params.plugin_id, params.installed)
            })
            .await?
            .map(|()| OkResult::ok())
            .map_err(|error| ApiError::from(error).scoped_not_found("plugin_not_found"))
        },
    );
}

#[cfg(test)]
mod token_setup_params_tests {
    use super::*;
    #[test]
    fn setup_defaults_to_file_and_rejects_client_filesystem_paths() {
        let params: PluginTokenImportParams =
            serde_json::from_value(serde_json::json!({"pluginId":"repo.game"})).unwrap();
        assert_eq!(params.mode, "file");
        assert!(serde_json::from_value::<PluginTokenImportParams>(
            serde_json::json!({"pluginId":"repo.game","path":"/private/config"})
        )
        .is_err());
        let params:PluginTokenImportParams=serde_json::from_value(serde_json::json!({"pluginId":"repo.game","mode":"candidate","candidateId":"0123456789abcdef"})).unwrap();
        assert_eq!(params.candidate_id.as_deref(), Some("0123456789abcdef"));
    }
}
