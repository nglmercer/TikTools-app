//! Post-installation dynamic style compilation.
//!
//! After a package swaps in, its extraction sources plus its optional `recipes.css`
//! compile through the same utility pipeline the host uses. Artifacts land in the
//! store cache — never inside the package tree, whose exact checksum inventory must
//! stay untouched for rollback proofs. Compilation failures never fail the install:
//! activation already committed, so the plugin installs without dynamic styles and
//! the warning names the cause.

use std::fs;
use std::path::Path;

use tiktools_plugin_api::{PluginManifest, ui::PluginUiMode};
use tiktools_plugin_package::MANIFEST_FILE;
use tiktools_utilitycss::{PluginStyleInput, compile_plugin_styles};

use crate::layout::StoreLayout;

/// Artifact file name inside the plugin's style cache directory.
pub const PLUGIN_STYLE_ARTIFACT: &str = "style.css";
/// Sidecar file carrying the content fingerprint for cache validation.
pub const PLUGIN_STYLE_FINGERPRINT: &str = "style.fingerprint";
/// Sidecar marking the exact host-document scope encoded into the artifact.
/// Its absence means the stylesheet is iframe-isolated output and must never
/// be injected into the privileged host document.
pub const PLUGIN_STYLE_SCOPE: &str = "style.scope";

/// The cache directory holding one plugin's compiled style artifacts.
pub fn plugin_style_cache_dir(layout: &StoreLayout, plugin_id: &str) -> std::path::PathBuf {
    layout.cache().join("plugin-styles").join(plugin_id)
}

/// Compiles one installed package's dynamic styles into the store cache.
///
/// Returns `true` when an artifact was written. Packages without extractable
/// style candidates and without a `recipes.css` produce no artifact at all, so
/// logic-only plugins never pay for an empty stylesheet. Compilation errors are
/// logged and swallowed: activation already committed and a missing artifact
/// degrades the plugin's appearance, never its installation.
pub fn compile_installed_plugin_styles(
    layout: &StoreLayout,
    plugin_id: &str,
    install_dir: &Path,
) -> bool {
    compile_plugin_styles_into(
        &plugin_style_cache_dir(layout, plugin_id),
        plugin_id,
        install_dir,
    )
}

/// Compiles one package's dynamic styles into an explicit cache directory.
/// Split from the installed-plugin wrapper so development staging can target
/// a cache that travels with the plugin directory.
pub fn compile_plugin_styles_into(cache_dir: &Path, plugin_id: &str, install_dir: &Path) -> bool {
    // Every activation recompiles from the live package: stale artifacts from a
    // replaced version must never survive an update or a rollback.
    let cache_dir = cache_dir.to_path_buf();
    if cache_dir.exists() {
        if let Err(cause) = fs::remove_dir_all(&cache_dir) {
            tracing::warn!(plugin = plugin_id, %cause, "stale plugin style cache removal failed");
        }
    }
    let recipes = install_dir.join("recipes.css");
    let scope = host_rendered_style_scope(install_dir, plugin_id);
    let input = PluginStyleInput {
        plugin_id: plugin_id.to_owned(),
        sources: vec![install_dir.to_path_buf()],
        recipes: recipes.exists().then_some(recipes),
        scope,
    };
    let build = match compile_plugin_styles(&input) {
        Ok(build) => build,
        Err(cause) => {
            tracing::warn!(plugin = plugin_id, %cause, "plugin style compilation failed");
            return false;
        }
    };
    if build.css.trim().is_empty() {
        return false;
    }
    if let Err(cause) = fs::create_dir_all(&cache_dir) {
        tracing::warn!(plugin = plugin_id, %cause, "plugin style cache creation failed");
        return false;
    }
    if let Err(cause) = fs::write(cache_dir.join(PLUGIN_STYLE_ARTIFACT), &build.css) {
        tracing::warn!(plugin = plugin_id, %cause, "plugin style artifact write failed");
        return false;
    }
    if let Err(cause) = fs::write(cache_dir.join(PLUGIN_STYLE_FINGERPRINT), &build.fingerprint) {
        tracing::warn!(plugin = plugin_id, %cause, "plugin style fingerprint write failed");
    }
    if let Some(scope) = &input.scope {
        if let Err(cause) = fs::write(cache_dir.join(PLUGIN_STYLE_SCOPE), scope) {
            tracing::warn!(plugin = plugin_id, %cause, "plugin style scope write failed");
            return false;
        }
    }
    true
}

/// Host-rendered declarative surfaces share one document-wide cascade, so
/// their utility stylesheet must be selector-scoped to the plugin subtree.
/// Typed `ui.mode = "declarative"` is the forward contract; legacy schema-v3
/// `pages` take the same host renderer through the compatibility adapter.
/// Explicit webview mode stays unscoped because its iframe is already isolated.
fn host_rendered_style_scope(install_dir: &Path, plugin_id: &str) -> Option<String> {
    let text = fs::read_to_string(install_dir.join(MANIFEST_FILE)).ok()?;
    let manifest = PluginManifest::from_json_str(&text).ok()?;
    let host_rendered = match manifest.ui.as_ref() {
        Some(ui) => ui.mode == PluginUiMode::Declarative,
        None => !manifest.pages.is_empty(),
    };
    host_rendered.then(|| format!(r#"[data-plugin-scope="{plugin_id}"]"#))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_layout(root: &Path) -> StoreLayout {
        StoreLayout::new(root.join("plugins"), root.join("store"))
    }

    #[test]
    fn writes_artifact_into_cache_not_package() {
        let root =
            std::env::temp_dir().join(format!("tiktools-install-style-{}", std::process::id()));
        let package = root.join("plugins").join("demo");
        fs::create_dir_all(&package).unwrap();
        fs::write(
            package.join("ui.html"),
            r#"<div class="flex items-center"></div>"#,
        )
        .unwrap();
        fs::write(package.join("recipes.css"), ".card { @apply flex p-4; }").unwrap();
        let layout = test_layout(&root);

        assert!(compile_installed_plugin_styles(&layout, "demo", &package));
        let cache = plugin_style_cache_dir(&layout, "demo");
        let css = fs::read_to_string(cache.join(PLUGIN_STYLE_ARTIFACT)).unwrap();
        assert!(css.contains(".card{"), "{css}");
        // the package tree stays exactly as packed: no generated files inside
        assert!(!package.join(PLUGIN_STYLE_ARTIFACT).exists());
        assert!(!package.join(".tiktools-style.css").exists());

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn declarative_host_ui_compiles_scoped_styles_with_a_cache_marker() {
        let root =
            std::env::temp_dir().join(format!("tiktools-install-scope-{}", std::process::id()));
        let package = root.join("plugins").join("demo");
        fs::create_dir_all(&package).unwrap();
        fs::write(
            package.join(MANIFEST_FILE),
            r#"{"schemaVersion":3,"id":"demo","name":"Demo","version":"1.0.0","runtime":"declarative","ui":{"apiVersion":1,"mode":"declarative","pages":[{"id":"main","title":{"default":"Main"},"body":{"type":"text","key":"intro","text":{"default":"Hello"}}}]}}"#,
        )
        .unwrap();
        fs::write(
            package.join("ui.html"),
            r#"<div class="flex"></div>"#,
        )
        .unwrap();
        fs::write(
            package.join("recipes.css"),
            "[data-plugin-node=\"intro\"] { @apply p-4; }",
        )
        .unwrap();
        let layout = test_layout(&root);

        assert!(compile_installed_plugin_styles(&layout, "demo", &package));
        let cache = plugin_style_cache_dir(&layout, "demo");
        let css = fs::read_to_string(cache.join(PLUGIN_STYLE_ARTIFACT)).unwrap();
        assert!(css.contains("[data-plugin-scope=\"demo\"] .flex"), "{css}");
        assert!(
            css.contains("[data-plugin-scope=\"demo\"] [data-plugin-node=\"intro\"]"),
            "{css}"
        );
        assert_eq!(
            fs::read_to_string(cache.join(PLUGIN_STYLE_SCOPE)).unwrap(),
            "[data-plugin-scope=\"demo\"]"
        );
        assert!(cache.join(PLUGIN_STYLE_FINGERPRINT).is_file());

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn writes_nothing_for_packages_without_styles() {
        let root =
            std::env::temp_dir().join(format!("tiktools-install-nostyle-{}", std::process::id()));
        let package = root.join("plugins").join("logic-only");
        fs::create_dir_all(&package).unwrap();
        fs::write(package.join("index.js"), "module.exports = {}").unwrap();
        let layout = test_layout(&root);

        assert!(!compile_installed_plugin_styles(
            &layout,
            "logic-only",
            &package
        ));
        assert!(
            !plugin_style_cache_dir(&layout, "logic-only")
                .join(PLUGIN_STYLE_ARTIFACT)
                .exists()
        );

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn scans_dist_directories_inside_packages() {
        let root =
            std::env::temp_dir().join(format!("tiktools-install-dist-{}", std::process::id()));
        let dist = root
            .join("plugins")
            .join("webview-demo")
            .join("ui")
            .join("dist");
        fs::create_dir_all(&dist).unwrap();
        fs::write(
            dist.join("index.html"),
            r#"<div class="items-center"></div>"#,
        )
        .unwrap();
        let layout = test_layout(&root);
        let package = root.join("plugins").join("webview-demo");

        assert!(compile_installed_plugin_styles(
            &layout,
            "webview-demo",
            &package
        ));
        let css = fs::read_to_string(
            plugin_style_cache_dir(&layout, "webview-demo").join(PLUGIN_STYLE_ARTIFACT),
        )
        .unwrap();
        assert!(css.contains("align-items:center"), "{css}");

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn references_cannot_escape_the_package() {
        let root =
            std::env::temp_dir().join(format!("tiktools-install-escape-{}", std::process::id()));
        let package = root.join("plugins").join("evil");
        fs::create_dir_all(&package).unwrap();
        fs::write(package.join("ui.html"), r#"<div class="flex"></div>"#).unwrap();
        let recipes = "@reference \"../../../../outside.css\";\n.card { @apply flex; }";
        fs::write(package.join("recipes.css"), recipes).unwrap();
        fs::write(root.join("outside.css"), ".leak { color: red; }").unwrap();
        let layout = test_layout(&root);

        // compilation fails confined, degrading to no artifact instead of reading host files
        assert!(!compile_installed_plugin_styles(&layout, "evil", &package));

        fs::remove_dir_all(&root).ok();
    }
}
