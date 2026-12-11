//! Plugin webview target resolution and asset confinement, independent of runtime mutation
//! and action execution.

use super::{PluginUiAssets, PluginUiStyles, PluginUiTarget};
use std::fs;

use crate::{control::OperationError, AppCore};

/// Mirrors the discovery-time `is_valid_ui_entry` rule so a tampered
/// manifest can never widen the servable directory at open time.
pub(super) fn is_confined_ui_entry(entry: &str) -> bool {
    if entry.len() > 256 || !entry.starts_with("ui/") || !entry.ends_with(".html") {
        return false;
    }
    if entry.contains('\\') {
        return false;
    }
    let path = std::path::Path::new(entry);
    !path.is_absolute()
        && path.components().all(|component| {
            matches!(
                component,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )
        })
}

#[cfg(feature = "plugin-install")]
fn artifact_cache_current(cache: &std::path::Path) -> bool {
    std::fs::read_to_string(cache.join(tiktools_toolchain_contract::ARTIFACT_FORMAT_FILE))
        .ok()
        .is_some_and(|version| {
            version.trim() == tiktools_toolchain_contract::ARTIFACT_FORMAT_VERSION
        })
}

/// Recompiles installed-plugin artifacts once when their cache predates the
/// versioned compiler output. Install and rollback already compile explicitly;
/// this path covers plugins that were installed before a host/toolchain
/// upgrade changed the artifact format. Development caches belong to the dev
/// CLI and are never rewritten by the host.
#[cfg(feature = "plugin-install")]
fn ensure_current_artifacts(
    core: &AppCore,
    plugin: &tiktools_plugin_loader::DiscoveredPlugin,
    cache: &std::path::Path,
) {
    if plugin.source == tiktools_plugin_loader::PluginSource::Development
        || artifact_cache_current(cache)
    {
        return;
    }
    crate::plugin_packages::compile_plugin_artifacts_through_toolchain(
        &core.plugins,
        cache,
        &plugin.manifest.id,
        &plugin.directory,
    );
}

impl AppCore {
    /// Resolves the isolated-UI target for a webview-mode plugin page.
    /// Fails when the plugin is missing, has no webview UI, the page is
    /// unknown, or the built entry asset is absent. The entry path is
    /// re-validated here (defense in depth: discovery already checked it)
    /// and the asset root is confined to the entry's own directory, so the
    /// desktop asset server can only serve built UI files — never the
    /// plugin manifest, settings, or backend.
    pub fn plugin_ui_target(
        &self,
        id: &str,
        page_id: &str,
    ) -> Result<PluginUiTarget, OperationError> {
        let assets = self.plugin_ui_assets(id)?;
        if !assets.page_ids.iter().any(|page| page == page_id) {
            return Err(OperationError::not_found(format!(
                "Plugin `{}` has no UI page `{page_id}`.",
                assets.id
            )));
        }
        let file = assets.directory.join(&assets.entry);
        if !file.is_file() {
            return Err(OperationError::unavailable(format!(
                "Plugin `{}` UI is not built (missing `{}`).",
                assets.id, assets.entry
            )));
        }
        Ok(PluginUiTarget {
            id: assets.id,
            name: assets.name,
            directory: assets.directory,
            asset_root: assets.asset_root,
            entry_file: assets.entry_file,
            page_id: page_id.to_owned(),
            style_cache: assets.style_cache,
        })
    }

    /// Resolves a webview-mode plugin's servable UI assets without
    /// selecting a page. The main window's shared asset server calls this
    /// per request to confine inline plugin frames; unknown plugins,
    /// declarative plugins, and escaping entries fail before any file is
    /// touched. Missing build output is left to the file server, which
    /// 404s naturally per asset.
    pub fn plugin_ui_assets(&self, id: &str) -> Result<PluginUiAssets, OperationError> {
        let plugin = self.require_discovered(id)?;
        let manifest = &plugin.manifest;
        let ui = manifest.ui.as_ref().ok_or_else(|| {
            OperationError::unavailable(format!("Plugin `{}` has no custom UI.", manifest.id))
        })?;
        if ui.mode != tiktools_plugin_api::ui::PluginUiMode::Webview {
            return Err(OperationError::unavailable(format!(
                "Plugin `{}` uses declarative UI; no isolated webview.",
                manifest.id
            )));
        }
        let entry = ui.entry.as_deref().ok_or_else(|| {
            OperationError::unavailable(format!(
                "Plugin `{}` webview UI has no entry asset.",
                manifest.id
            ))
        })?;
        if !is_confined_ui_entry(entry) {
            return Err(OperationError::invalid(format!(
                "Plugin `{}` UI entry `{entry}` escapes the ui/ asset directory.",
                manifest.id
            )));
        }
        let file = plugin.directory.join(entry);
        let asset_root = file
            .parent()
            .map(std::path::Path::to_path_buf)
            .unwrap_or_else(|| plugin.directory.clone());
        let entry_file = file
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "index.html".to_owned());
        let style_cache = self.plugin_style_cache(&plugin);
        #[cfg(feature = "plugin-install")]
        ensure_current_artifacts(self, &plugin, &style_cache);
        Ok(PluginUiAssets {
            id: manifest.id.clone(),
            name: manifest.name.clone(),
            directory: plugin.directory.clone(),
            asset_root,
            entry: entry.to_owned(),
            entry_file,
            page_ids: ui.pages.iter().map(|page| page.id.clone()).collect(),
            style_cache,
        })
    }

    /// Reads the validated scoped stylesheet artifact for a host-rendered
    /// declarative plugin surface. Both typed `ui.mode = "declarative"` and
    /// legacy schema-v3 `pages` render inside the privileged host document,
    /// so only artifacts carrying the exact scope marker for this plugin are
    /// served. Unscoped iframe artifacts and pre-migration caches degrade to
    /// `None` rather than risking a document-wide stylesheet.
    pub fn plugin_ui_styles(&self, id: &str) -> Result<PluginUiStyles, OperationError> {
        const MAX_SCOPED_STYLE_BYTES: u64 = 4 * 1024 * 1024;

        let plugin = self.require_discovered(id)?;
        let manifest = &plugin.manifest;
        let host_rendered = match manifest.ui.as_ref() {
            Some(ui) => ui.mode == tiktools_plugin_api::ui::PluginUiMode::Declarative,
            None => !manifest.pages.is_empty(),
        };
        if !host_rendered {
            return Err(OperationError::unavailable(format!(
                "Plugin `{}` has no host-rendered UI stylesheet.",
                manifest.id
            )));
        }
        let expected_scope = format!(r#"[data-plugin-scope="{}"]"#, manifest.id);
        let cache = self.plugin_style_cache(&plugin);
        let scope = fs::read_to_string(cache.join("style.scope")).ok();
        let css_path = cache.join("style.css");
        if scope.as_deref() != Some(expected_scope.as_str()) || !css_path.is_file() {
            return Ok(PluginUiStyles {
                plugin_id: manifest.id.clone(),
                css: None,
                fingerprint: None,
            });
        }
        let bytes = fs::metadata(&css_path)
            .map_err(|_| OperationError::unavailable("plugin stylesheet is unavailable"))?
            .len();
        if bytes > MAX_SCOPED_STYLE_BYTES {
            return Err(OperationError::unavailable(
                "plugin stylesheet exceeds the host-document size limit",
            ));
        }
        let css = fs::read_to_string(&css_path)
            .map_err(|_| OperationError::unavailable("plugin stylesheet is unavailable"))?;
        let fingerprint = fs::read_to_string(cache.join("style.fingerprint"))
            .ok()
            .map(|fingerprint| fingerprint.trim().to_owned())
            .filter(|fingerprint| !fingerprint.is_empty());
        Ok(PluginUiStyles {
            plugin_id: manifest.id.clone(),
            css: Some(css),
            fingerprint,
        })
    }

    /// Development plugins read their artifacts from a cache inside the
    /// plugin directory itself: the dev CLI is a separate process whose
    /// store resolution may not match the host's, and the directory cache
    /// can never collide with an installed copy sharing the id. Installed
    /// plugins keep the store cache, which install and rollback rewrite.
    fn plugin_style_cache(
        &self,
        plugin: &tiktools_plugin_loader::DiscoveredPlugin,
    ) -> std::path::PathBuf {
        if plugin.source == tiktools_plugin_loader::PluginSource::Development {
            plugin.directory.join(".devcache")
        } else {
            self.db
                .paths()
                .plugin_store()
                .join("cache")
                .join("plugin-styles")
                .join(&plugin.manifest.id)
        }
    }
}

#[cfg(all(test, feature = "plugin-install"))]
mod tests {
    use super::artifact_cache_current;

    #[test]
    fn artifact_cache_accepts_only_the_current_format_marker() {
        let root = std::env::temp_dir().join(format!(
            "tiktools-artifact-format-test-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).unwrap();
        assert!(!artifact_cache_current(&root));
        std::fs::write(
            root.join(tiktools_toolchain_contract::ARTIFACT_FORMAT_FILE),
            tiktools_toolchain_contract::ARTIFACT_FORMAT_VERSION,
        )
        .unwrap();
        assert!(artifact_cache_current(&root));
        let _ = std::fs::remove_dir_all(root);
    }
}
