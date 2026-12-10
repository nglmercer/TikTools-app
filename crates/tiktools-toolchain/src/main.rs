#![forbid(unsafe_code)]
#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

use serde_json::Value;
use tiktools_plugin_sdk::prelude::*;
use tiktools_toolchain_contract::{
    CompilePluginArtifactsRequest, CompilePluginArtifactsResponse, CompileWidgetRequest,
    CompileWidgetResponse, COMPILE_PLUGIN_ARTIFACTS_ACTION, COMPILE_WIDGET_ACTION,
};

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
        let package = root.join("package");
        let cache = root.join("cache");
        std::fs::create_dir_all(&package).unwrap();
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
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn package_manifest_parses_as_a_process_plugin() {
        tiktools_plugin_api::PluginManifest::from_json_str(include_str!("../plugin.json")).unwrap();
    }
}
