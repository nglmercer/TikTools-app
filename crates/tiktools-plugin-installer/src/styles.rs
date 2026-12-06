//! Post-installation dynamic style compilation.
//!
//! After a package swaps in, its declared extraction sources plus its optional
//! `recipes.css` compile through the same utility pipeline the host uses. The
//! artifact lands beside the package content so the iframe renderer can inject
//! it without touching the compiler at load time. Compilation failures never
//! fail the install: the activation already committed, so the plugin installs
//! without dynamic styles and the warning names the cause.

use std::fs;
use std::path::Path;

use tiktools_utilitycss::{compile_plugin_styles, PluginStyleInput};

/// Artifact file carrying the compiled plugin stylesheet inside the install directory.
pub const PLUGIN_STYLE_ARTIFACT: &str = ".tiktools-style.css";
/// Sidecar file carrying the content fingerprint for cache validation.
pub const PLUGIN_STYLE_FINGERPRINT: &str = ".tiktools-style.fingerprint";

/// Compiles one installed package's dynamic styles into its install directory.
///
/// Returns `true` when an artifact was written. Packages without extractable
/// style candidates and without a `recipes.css` produce no artifact at all, so
/// logic-only plugins never pay for an empty stylesheet. Compilation errors are
/// logged and swallowed: activation already committed and a missing artifact
/// degrades the plugin's appearance, never its installation.
pub fn compile_installed_plugin_styles(plugin_id: &str, install_dir: &Path) -> bool {
    let recipes = install_dir.join("recipes.css");
    let input = PluginStyleInput {
        plugin_id: plugin_id.to_owned(),
        sources: vec![install_dir.to_path_buf()],
        recipes: recipes.exists().then_some(recipes),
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
    let artifact = install_dir.join(PLUGIN_STYLE_ARTIFACT);
    if let Err(cause) = fs::write(&artifact, &build.css) {
        tracing::warn!(plugin = plugin_id, %cause, "plugin style artifact write failed");
        return false;
    }
    if let Err(cause) = fs::write(install_dir.join(PLUGIN_STYLE_FINGERPRINT), &build.fingerprint) {
        tracing::warn!(plugin = plugin_id, %cause, "plugin style fingerprint write failed");
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_artifact_for_packages_with_style_sources() {
        let root = std::env::temp_dir().join(format!("tiktools-install-style-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("ui.html"), r#"<div class="flex items-center"></div>"#).unwrap();
        fs::write(root.join("recipes.css"), ".card { @apply flex p-4; }").unwrap();

        assert!(compile_installed_plugin_styles("demo", &root));
        let css = fs::read_to_string(root.join(PLUGIN_STYLE_ARTIFACT)).unwrap();
        assert!(css.contains(".card{"), "{css}");
        assert!(!fs::read_to_string(root.join(PLUGIN_STYLE_FINGERPRINT)).unwrap().is_empty());

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn writes_nothing_for_packages_without_styles() {
        let root = std::env::temp_dir().join(format!("tiktools-install-nostyle-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("index.js"), "module.exports = {}").unwrap();

        assert!(!compile_installed_plugin_styles("logic-only", &root));
        assert!(!root.join(PLUGIN_STYLE_ARTIFACT).exists());

        fs::remove_dir_all(&root).ok();
    }
}
