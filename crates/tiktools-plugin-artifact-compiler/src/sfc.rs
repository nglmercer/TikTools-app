//! Post-installation Vue SFC compilation through the embedded vize compiler.
//!
//! Plugin packages author interfaces as `.vue` single-file components. At install
//! time each compiles to plain JavaScript through the same vize toolchain the host
//! uses for linting and type checking, so plugin runtime execution needs no compiler,
//! no transpiler and no eval — the iframe loads static JavaScript. Compilation
//! failures degrade exactly like style failures: the activation already committed,
//! so the plugin installs without the broken component and the warning names the cause.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use vize_atelier_sfc::{
    compile_sfc_for_embedding, is_plain_javascript, parse_sfc, transform_tsx_to_automatic_js,
    transform_typescript_to_js, SfcCompileOptions, SfcParseOptions,
};

use crate::styles::plugin_style_cache_dir;
use crate::StoreLayout;

/// Compiles every `.vue` component of one installed package into the store cache.
///
/// Layout mirrors the package structure under `sfc/`: `ui/dist/App.vue` compiles to
/// `sfc/ui/dist/App.vue.js`, so the renderer resolves components by their package
/// path. Returns the number of components compiled.
pub fn compile_installed_plugin_sfcs(
    layout: &StoreLayout,
    plugin_id: &str,
    install_dir: &Path,
) -> usize {
    compile_plugin_sfcs_into(
        &plugin_style_cache_dir(layout, plugin_id),
        plugin_id,
        install_dir,
    )
}

/// Compiles every `.vue` component under `install_dir` into `cache_dir`'s
/// `sfc/` mirror. Split from the installed-plugin wrapper so development
/// staging can target a cache that travels with the plugin directory.
pub fn compile_plugin_sfcs_into(cache_dir: &Path, plugin_id: &str, install_dir: &Path) -> usize {
    let mut sources = Vec::new();
    collect_module_files(install_dir, install_dir, &mut sources);
    // This module owns the `sfc/` mirror and its aggregate stylesheet. Clean
    // only those artifacts: `style.css` in the same cache belongs to the
    // utility pipeline, which runs first and must survive recompilation.
    let sfc_root = cache_dir.join("sfc");
    if sfc_root.exists() {
        if let Err(cause) = fs::remove_dir_all(&sfc_root) {
            tracing::warn!(plugin = plugin_id, %cause, "stale plugin sfc cache removal failed");
        }
    }
    let aggregate_style = cache_dir.join(PLUGIN_SFC_STYLE_ARTIFACT);
    if aggregate_style.exists() {
        if let Err(cause) = fs::remove_file(&aggregate_style) {
            tracing::warn!(plugin = plugin_id, %cause, "stale plugin sfc stylesheet removal failed");
        }
    }
    let mut relatives = Vec::new();
    for source in sources {
        let Ok(relative) = source.strip_prefix(install_dir) else {
            continue;
        };
        let relative = relative.to_path_buf();
        relatives.push((source, relative));
    }
    let had_components = relatives
        .iter()
        .any(|(_, relative)| module_kind(relative) == Some(ModuleKind::Component));

    // Compile first, write later. A component or helper that references a
    // missing or invalid module must not leave a runtime-broken artifact in
    // the cache, and pruning can cascade through the graph (a component whose
    // child failed is itself unavailable).
    let mut catalog = ModuleCatalog::default();
    for (source, relative) in relatives {
        match module_kind(&relative) {
            Some(ModuleKind::Component) => {
                if let Some(component) = compile_component(&source, &relative, plugin_id) {
                    catalog.components.insert(relative, component);
                }
            }
            Some(ModuleKind::JavaScript | ModuleKind::TypeScript) => {
                if let Some(code) = prepare_helper_module(&source, &relative, plugin_id) {
                    catalog.helpers.insert(relative, code);
                }
            }
            None => {}
        }
    }
    retain_reachable_modules(&mut catalog);
    remove_artifact_collisions(&mut catalog, plugin_id);
    prune_unresolved_modules(&mut catalog, plugin_id);
    retain_reachable_modules(&mut catalog);

    for (relative, code) in &catalog.helpers {
        let Some(artifact_relative) = artifact_module_path(relative) else {
            continue;
        };
        let (code, unresolved) = rewrite_module_imports(code, plugin_id, relative, &catalog);
        if !unresolved.is_empty() {
            tracing::warn!(
                plugin = plugin_id,
                path = %relative.display(),
                imports = ?unresolved,
                "plugin helper references unavailable modules; skipping"
            );
            continue;
        }
        write_module_artifact(cache_dir, &artifact_relative, &code, plugin_id);
    }

    let mut component_styles = String::new();
    let mut compiled = 0;
    for (relative, component) in &catalog.components {
        let Some(artifact_relative) = artifact_module_path(relative) else {
            continue;
        };
        // The import map is unavailable inside the strict plugin CSP (inline
        // scripts are blocked), so compiled artifacts cannot resolve the bare
        // `vue` specifier at runtime. Rewrite it to the transport-independent
        // relative host-resource URL — resolution is a build-time concern and
        // the installer is the build system for these artifacts. Both quote styles appear: vize
        // emits double quotes while re-emitted user code may keep single ones.
        let (code, unresolved) =
            rewrite_module_imports(&component.code, plugin_id, relative, &catalog);
        if !unresolved.is_empty() {
            tracing::warn!(
                plugin = plugin_id,
                path = %relative.display(),
                imports = ?unresolved,
                "plugin sfc references unavailable modules; skipping"
            );
            continue;
        }
        if write_module_artifact(cache_dir, &artifact_relative, &code, plugin_id) {
            compiled += 1;
        }
        // `<style>` blocks do not ride inside the JavaScript payload — vize hands
        // them back separately, so they need their own artifact or the component
        // renders unstyled.
        if let Some(css) = &component.css {
            component_styles.push_str(css.trim_end());
            component_styles.push('\n');
            let css_target = cache_dir
                .join("sfc")
                .join(&artifact_relative)
                .with_extension("css");
            if let Err(cause) = fs::write(&css_target, css) {
                tracing::warn!(plugin = plugin_id, path = %css_target.display(), %cause, "plugin sfc style artifact write failed");
            }
        }
    }
    // Plugin HTML cannot know which components carry `<style>` blocks, and a
    // strict CSP forbids the runtime insertion vize's browser build would use
    // in a bundler-less setup. The installer therefore aggregates every block
    // into one deterministic artifact the page can link once.
    if had_components {
        if let Err(cause) = fs::create_dir_all(cache_dir) {
            tracing::warn!(plugin = plugin_id, %cause, "plugin sfc cache creation failed");
            return compiled;
        }
        if let Err(cause) = fs::write(&aggregate_style, component_styles) {
            tracing::warn!(plugin = plugin_id, path = %aggregate_style.display(), %cause, "plugin sfc aggregate stylesheet write failed");
        }
    }
    compiled
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ModuleKind {
    Component,
    JavaScript,
    TypeScript,
}

fn module_kind(path: &Path) -> Option<ModuleKind> {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("vue") => Some(ModuleKind::Component),
        Some("js") => Some(ModuleKind::JavaScript),
        Some("ts") => Some(ModuleKind::TypeScript),
        _ => None,
    }
}

struct CompiledComponent {
    code: String,
    css: Option<String>,
}

#[derive(Default)]
struct ModuleCatalog {
    components: BTreeMap<PathBuf, CompiledComponent>,
    helpers: BTreeMap<PathBuf, String>,
}

impl ModuleCatalog {
    fn contains(&self, path: &Path) -> bool {
        self.components.contains_key(path) || self.helpers.contains_key(path)
    }

    fn paths(&self) -> impl Iterator<Item = &PathBuf> {
        self.components.keys().chain(self.helpers.keys())
    }

    fn code(&self, path: &Path) -> Option<&str> {
        if let Some(component) = self.components.get(path) {
            return Some(&component.code);
        }
        self.helpers.get(path).map(String::as_str)
    }

    fn remove(&mut self, path: &Path) {
        self.components.remove(path);
        self.helpers.remove(path);
    }
}

fn compile_component(source: &Path, relative: &Path, plugin_id: &str) -> Option<CompiledComponent> {
    let content = match fs::read_to_string(source) {
        Ok(content) => content,
        Err(cause) => {
            tracing::warn!(plugin = plugin_id, path = %source.display(), %cause, "plugin sfc read failed");
            return None;
        }
    };
    // The real file path matters: macro type resolution (`defineProps` with types
    // imported from sibling files) resolves against it.
    let options = SfcParseOptions {
        filename: source.display().to_string().into(),
        ..SfcParseOptions::default()
    };
    let descriptor = match parse_sfc(&content, options) {
        Ok(descriptor) => descriptor,
        Err(cause) => {
            tracing::warn!(plugin = plugin_id, path = %relative.display(), error = ?cause, "plugin sfc parse failed");
            return None;
        }
    };
    // Blocks referencing external files (`src` attributes) or external
    // template languages (pug and friends) read host files relative to
    // the component path at compile time, and their contents land in
    // the generated output — an exfiltration channel a pure-UI plugin
    // could reach through settings sync. Plugin components must be
    // self-contained: anything external is rejected before compilation.
    if let Some(reason) = external_reference_reason(&descriptor) {
        tracing::warn!(plugin = plugin_id, path = %relative.display(), %reason, "plugin sfc uses external references; skipping");
        return None;
    }
    let result = match compile_sfc_for_embedding(&descriptor, SfcCompileOptions::default()) {
        Ok(result) => result,
        Err(cause) => {
            tracing::warn!(plugin = plugin_id, path = %relative.display(), error = ?cause, "plugin sfc compile failed");
            return None;
        }
    };
    // compile_sfc can return partial output alongside error diagnostics (a broken
    // template yields script-only code with no render function); treat diagnostics
    // as failure rather than caching a hollow component.
    if !result.errors.is_empty() {
        tracing::warn!(plugin = plugin_id, path = %relative.display(), errors = ?result.errors, "plugin sfc compile failed");
        return None;
    }
    if !result.exports_component {
        tracing::warn!(plugin = plugin_id, path = %relative.display(), "plugin sfc component export could not be assembled; skipping");
        return None;
    }
    let code = if component_uses_jsx(&descriptor) {
        transform_tsx_to_automatic_js(&result.code, "@tiktools/plugin-ui").to_string()
    } else {
        result.code.to_string()
    };
    Some(CompiledComponent {
        code,
        css: result.css.map(|css| css.to_string()),
    })
}

fn component_uses_jsx(descriptor: &vize_atelier_sfc::SfcDescriptor) -> bool {
    descriptor
        .script
        .iter()
        .chain(descriptor.script_setup.iter())
        .any(|block| matches!(block.lang.as_deref(), Some("jsx" | "tsx")))
}

fn prepare_helper_module(source: &Path, relative: &Path, plugin_id: &str) -> Option<String> {
    let content = match fs::read_to_string(source) {
        Ok(content) => content,
        Err(cause) => {
            tracing::warn!(plugin = plugin_id, path = %source.display(), %cause, "plugin helper read failed");
            return None;
        }
    };
    let code = if module_kind(relative) == Some(ModuleKind::TypeScript) {
        transform_typescript_to_js(&content).to_string()
    } else {
        content
    };
    if !is_plain_javascript(&code) {
        tracing::warn!(plugin = plugin_id, path = %relative.display(), "plugin helper does not compile to plain JavaScript; skipping");
        return None;
    }
    Some(code)
}

fn write_module_artifact(
    cache_dir: &Path,
    artifact_relative: &Path,
    code: &str,
    plugin_id: &str,
) -> bool {
    let target = cache_dir.join("sfc").join(artifact_relative);
    if let Some(parent) = target.parent() {
        if let Err(cause) = fs::create_dir_all(parent) {
            tracing::warn!(plugin = plugin_id, %cause, "plugin sfc cache creation failed");
            return false;
        }
    }
    match fs::write(&target, code) {
        Ok(()) => true,
        Err(cause) => {
            tracing::warn!(plugin = plugin_id, path = %target.display(), %cause, "plugin sfc artifact write failed");
            false
        }
    }
}

/// Aggregate stylesheet artifact carrying every component `<style>` block.
/// Pages link it once next to the utility stylesheet; individual `.vue.css`
/// artifacts remain available for diagnostics and deliberate granular loading.
pub const PLUGIN_SFC_STYLE_ARTIFACT: &str = "sfc.css";

static RELATIVE_MODULE_SPECIFIER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?P<prefix>\b(?:import\s*\(\s*|import\s+(?:[^;"']*?\s+from\s*)?|export\s+[^;"']*?\s+from\s*)["'])(?P<spec>\.{1,2}/[^"']+)(?P<suffix>["'])"#,
    )
    .expect("relative module specifier regex should compile")
});

static FIRST_PARTY_PLUGIN_UI_SPECIFIER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?P<prefix>\b(?:import\s*\(\s*|import\s+(?:[^;"']*?\s+from\s*)?|export\s+[^;"']*?\s+from\s*)["'])(?P<spec>@tiktools/plugin-ui(?:/(?:tour|icons|kit|guides|jsx-runtime))?)(?P<suffix>["'])"#,
    )
    .expect("first-party plugin-ui specifier regex should compile")
});
/// Collects module sources under one directory in deterministic order,
/// skipping dependency and VCS directories. `.vue` components are collected
/// anywhere in the package; plain helpers are part of the no-build contract
/// only inside the confined `ui/` tree. Symlinks are not followed: copying a
/// helper verbatim must never become a host-file read primitive.
fn collect_module_files(root: &Path, dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    const IGNORED: &[&str] = &[".devcache", ".git", "node_modules", "target"];
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            if entry
                .file_name()
                .to_str()
                .is_some_and(|name| IGNORED.contains(&name))
            {
                continue;
            }
            collect_module_files(root, &path, out);
        } else if file_type.is_file() {
            match module_kind(&path) {
                Some(ModuleKind::Component) => out.push(path),
                Some(ModuleKind::JavaScript | ModuleKind::TypeScript)
                    if inside_ui_tree(root, &path) =>
                {
                    out.push(path);
                }
                _ => {}
            }
        }
    }
}

fn inside_ui_tree(root: &Path, path: &Path) -> bool {
    let Ok(relative) = path.strip_prefix(root) else {
        return false;
    };
    matches!(
        relative.components().next(),
        Some(Component::Normal(first)) if first == std::ffi::OsStr::new("ui")
    )
}

mod rewrite;
use rewrite::*;

#[cfg(test)]
mod tests;
