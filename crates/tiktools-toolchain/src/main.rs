#![forbid(unsafe_code)]
#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

use serde_json::Value;
use tiktools_plugin_sdk::prelude::*;
use tiktools_toolchain_contract::{
    CompilePluginArtifactsRequest, CompilePluginArtifactsResponse, CompileWidgetRequest,
    CompileWidgetResponse, ARTIFACT_FORMAT_FILE, ARTIFACT_FORMAT_VERSION,
    COMPILE_PLUGIN_ARTIFACTS_ACTION, COMPILE_WIDGET_ACTION,
};

fn validate_compile_artifacts_request(request: &CompilePluginArtifactsRequest) -> PluginResult<()> {
    if !tiktools_plugin_api::manifest::is_valid_plugin_id(&request.plugin_id) {
        return Err(PluginError::invalid_request(
            "compile plugin artifacts request has an invalid plugin id",
        ));
    }
    if !request.cache_dir.is_absolute() || !request.install_dir.is_absolute() {
        return Err(PluginError::invalid_request(
            "compile plugin artifacts paths must be absolute",
        ));
    }
    if request.cache_dir.file_name().and_then(|part| part.to_str())
        != Some(request.plugin_id.as_str())
        || request
            .cache_dir
            .parent()
            .and_then(|parent| parent.file_name())
            .and_then(|part| part.to_str())
            != Some("plugin-styles")
        || request
            .install_dir
            .file_name()
            .and_then(|part| part.to_str())
            != Some(request.plugin_id.as_str())
    {
        return Err(PluginError::invalid_request(
            "compile plugin artifacts paths do not match the plugin store layout",
        ));
    }
    let manifest =
        std::fs::read_to_string(request.install_dir.join("plugin.json")).map_err(|error| {
            PluginError::invalid_request(format!("plugin manifest is unreadable: {error}"))
        })?;
    let manifest =
        tiktools_plugin_api::PluginManifest::from_json_str(&manifest).map_err(|error| {
            PluginError::invalid_request(format!("plugin manifest is invalid: {error}"))
        })?;
    if manifest.id != request.plugin_id {
        return Err(PluginError::invalid_request(
            "compile plugin artifacts plugin id does not match the package manifest",
        ));
    }
    Ok(())
}

#[derive(Default)]
struct ToolchainPlugin;

impl Plugin for ToolchainPlugin {
    fn action(&mut self, _context: &PluginContext, call: ActionCall) -> PluginResult<ActionResult> {
        let result = match call.action_type() {
            Some(COMPILE_WIDGET_ACTION) => {
                let request: CompileWidgetRequest = serde_json::from_value(Value::Object(
                    call.config().clone(),
                ))
                .map_err(|error| {
                    PluginError::invalid_request(format!("invalid compile widget request: {error}"))
                })?;
                let response = match tiktools_widget_template::compile_template(
                    &request.source,
                    &request.behavior,
                    &request.scope,
                ) {
                    Ok(compiled) => CompileWidgetResponse::compiled(compiled),
                    Err(diagnostics) => CompileWidgetResponse::diagnostics(diagnostics),
                };
                serde_json::to_value(response).map_err(|error| {
                    PluginError::other(format!("could not encode compile widget response: {error}"))
                })?
            }
            Some(COMPILE_PLUGIN_ARTIFACTS_ACTION) => {
                let request: CompilePluginArtifactsRequest = serde_json::from_value(Value::Object(
                    call.config().clone(),
                ))
                .map_err(|error| {
                    PluginError::invalid_request(format!(
                        "invalid compile plugin artifacts request: {error}"
                    ))
                })?;
                validate_compile_artifacts_request(&request)?;
                let styles = tiktools_plugin_artifact_compiler::compile_plugin_styles_into(
                    &request.cache_dir,
                    &request.plugin_id,
                    &request.install_dir,
                );
                let sfcs = tiktools_plugin_artifact_compiler::compile_plugin_sfcs_into(
                    &request.cache_dir,
                    &request.plugin_id,
                    &request.install_dir,
                );
                // The marker is best-effort like compilation itself: a cache
                // without it is simply recompiled on the next explicit install
                // or UI access. It is written only after both compiler passes.
                if let Err(error) = std::fs::create_dir_all(&request.cache_dir).and_then(|_| {
                    std::fs::write(
                        request.cache_dir.join(ARTIFACT_FORMAT_FILE),
                        ARTIFACT_FORMAT_VERSION,
                    )
                }) {
                    eprintln!(
                        "plugin artifact format marker write failed for {}: {error}",
                        request.plugin_id
                    );
                }
                serde_json::to_value(CompilePluginArtifactsResponse { styles, sfcs }).map_err(
                    |error| {
                        PluginError::other(format!(
                            "could not encode compile plugin artifacts response: {error}"
                        ))
                    },
                )?
            }
            action => {
                return Err(PluginError::unsupported(format!(
                    "toolchain action `{}`",
                    action.unwrap_or("<missing>")
                )))
            }
        };
        Ok(ActionResult::default().result(result))
    }
}

tiktools_process_plugin!(ToolchainPlugin);

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn compile_widget_action_returns_structured_output() {
        let mut plugin = ToolchainPlugin;
        let context = PluginContext::for_native_abi_v1();
        let call = ActionCall {
            action: json!({
                "typeId": COMPILE_WIDGET_ACTION,
                "config": {
                    "source": "<template><p class=\"flex\">{{ name }}</p></template>",
                    "behavior": {"type": "alert", "event": "follow", "visibleMs": 4000},
                    "scope": "[data-widget-doc=\"doc-1\"]"
                }
            }),
            event: json!({}),
        };
        let result = plugin.action(&context, call).unwrap();
        let response: CompileWidgetResponse =
            serde_json::from_value(result.result.unwrap()).unwrap();
        let compiled = response.compiled.unwrap();
        assert!(compiled.css.contains("flex"));
        assert!(compiled.js.contains("name"));
    }

    #[test]
    fn compile_widget_action_returns_diagnostics_without_failing_the_process() {
        let mut plugin = ToolchainPlugin;
        let context = PluginContext::for_native_abi_v1();
        let call = ActionCall {
            action: json!({
                "typeId": COMPILE_WIDGET_ACTION,
                "config": {
                    "source": "<template><p>{{ secret }}</p></template>",
                    "behavior": {"type": "alert", "event": "follow", "visibleMs": 4000},
                    "scope": "[data-widget-doc=\"doc-1\"]"
                }
            }),
            event: json!({}),
        };
        let result = plugin.action(&context, call).unwrap();
        let response: CompileWidgetResponse =
            serde_json::from_value(result.result.unwrap()).unwrap();
        assert!(response.compiled.is_none());
        assert!(!response.diagnostics.is_empty());
    }

    #[test]
    fn compile_plugin_artifacts_action_uses_explicit_cache_and_package_paths() {
        let root = std::env::temp_dir().join(format!(
            "tiktools-toolchain-artifacts-{}",
            std::process::id()
        ));
        let package = root.join("plugins/demo");
        let cache = root.join("store/cache/plugin-styles/demo");
        std::fs::create_dir_all(&package).unwrap();
        std::fs::write(
            package.join("plugin.json"),
            r#"{"schemaVersion":2,"id":"demo","name":"Demo","version":"1.0.0","runtime":"process","entry":"demo"}"#,
        )
        .unwrap();
        std::fs::write(package.join("index.js"), "module.exports = {}").unwrap();
        let mut plugin = ToolchainPlugin;
        let context = PluginContext::for_native_abi_v1();
        let call = ActionCall {
            action: json!({
                "typeId": COMPILE_PLUGIN_ARTIFACTS_ACTION,
                "config": {
                    "cacheDir": cache,
                    "pluginId": "demo",
                    "installDir": package,
                }
            }),
            event: json!({}),
        };

        let result = plugin.action(&context, call).unwrap();
        let response: CompilePluginArtifactsResponse =
            serde_json::from_value(result.result.unwrap()).unwrap();

        assert!(!response.styles);
        assert_eq!(response.sfcs, 0);
        assert_eq!(
            std::fs::read_to_string(cache.join(ARTIFACT_FORMAT_FILE)).unwrap(),
            ARTIFACT_FORMAT_VERSION
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn compile_plugin_artifacts_rejects_paths_outside_the_store_layout() {
        let root = std::env::temp_dir().join(format!(
            "tiktools-toolchain-artifacts-invalid-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let mut plugin = ToolchainPlugin;
        let context = PluginContext::for_native_abi_v1();
        let call = ActionCall {
            action: json!({
                "typeId": COMPILE_PLUGIN_ARTIFACTS_ACTION,
                "config": {
                    "cacheDir": root,
                    "pluginId": "demo",
                    "installDir": root,
                }
            }),
            event: json!({}),
        };

        assert!(plugin.action(&context, call).is_err());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn package_manifest_parses_as_a_process_plugin() {
        tiktools_plugin_api::PluginManifest::from_json_str(include_str!("../plugin.json")).unwrap();
    }
}
