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
use vize_atelier_sfc::compile_script::typescript::{
    is_plain_javascript, transform_tsx_to_automatic_js, transform_typescript_to_js,
};
use vize_atelier_sfc::{compile_sfc, parse_sfc, SfcCompileOptions, SfcParseOptions};

use crate::layout::StoreLayout;
use crate::styles::plugin_style_cache_dir;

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
        // `vue` specifier at runtime. Rewrite it to the absolute host-resource
        // URL — resolution is a build-time concern and the installer is the
        // build system for these artifacts. Both quote styles appear: vize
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
    let result = match compile_sfc(&descriptor, SfcCompileOptions::default()) {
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

/// Rewrites runtime module specifiers in one compiled artifact. Bare `vue`
/// resolves to the vendored host runtime, while relative component/helper
/// imports resolve to the mirrored artifacts produced by this compilation.
/// Every unresolved relative static import is reported: leaving it unchanged
/// would cache a module the browser cannot execute.
fn rewrite_module_imports(
    code: &str,
    plugin_id: &str,
    importer: &Path,
    catalog: &ModuleCatalog,
) -> (String, Vec<String>) {
    let code = rewrite_vue_imports(code, plugin_id);
    let code = rewrite_plugin_ui_imports(&code, plugin_id);
    let mut unresolved = BTreeSet::new();
    let rewritten = RELATIVE_MODULE_SPECIFIER
        .replace_all(&code, |captures: &regex::Captures<'_>| {
            let specifier = captures.name("spec").expect("spec capture").as_str();
            let Some(target) = resolve_module_specifier(specifier, importer, catalog) else {
                unresolved.insert(specifier.to_owned());
                return captures.get(0).expect("full capture").as_str().to_owned();
            };
            let Some(artifact) = artifact_module_specifier(importer, &target) else {
                unresolved.insert(specifier.to_owned());
                return captures.get(0).expect("full capture").as_str().to_owned();
            };
            format!(
                "{}{}{}",
                captures.name("prefix").expect("prefix capture").as_str(),
                artifact,
                captures.name("suffix").expect("suffix capture").as_str()
            )
        })
        .into_owned();
    (rewritten, unresolved.into_iter().collect())
}

fn relative_module_specifiers(code: &str) -> Vec<String> {
    RELATIVE_MODULE_SPECIFIER
        .captures_iter(code)
        .filter_map(|captures| captures.name("spec"))
        .map(|specifier| specifier.as_str().to_owned())
        .collect()
}

/// Keeps only helpers reachable from compiled components. Standalone scripts
/// such as a page's `main.js` are already served from the package tree and are
/// not SFC helper modules merely because they live under `ui/`; copying them
/// into the compiler cache would also make their `__tiktools` artifact URLs
/// look like unresolved source imports.
fn retain_reachable_modules(catalog: &mut ModuleCatalog) {
    let mut reachable: BTreeSet<PathBuf> = catalog.components.keys().cloned().collect();
    let mut pending: Vec<PathBuf> = reachable.iter().cloned().collect();
    while let Some(source) = pending.pop() {
        let Some(code) = catalog.code(&source) else {
            continue;
        };
        for specifier in relative_module_specifiers(code) {
            if let Some(target) = resolve_module_specifier(&specifier, &source, catalog) {
                if reachable.insert(target.clone()) {
                    pending.push(target);
                }
            }
        }
    }
    catalog.helpers.retain(|path, _| reachable.contains(path));
}

/// Removes modules whose mirrored artifact names collide. The common case is
/// `foo.js` next to `foo.ts` (both emit `foo.js`); choosing one silently
/// would make the other import the wrong implementation, so neither enters
/// the module graph. A helper named `foo.vue.js` likewise collides with the
/// artifact of `foo.vue`.
fn remove_artifact_collisions(catalog: &mut ModuleCatalog, plugin_id: &str) {
    let mut artifacts: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
    for source in catalog.paths() {
        if let Some(artifact) = artifact_module_path(source) {
            artifacts.entry(artifact).or_default().push(source.clone());
        }
    }
    for (artifact, sources) in artifacts {
        if sources.len() == 1 {
            continue;
        }
        tracing::warn!(
            plugin = plugin_id,
            artifact = %artifact.display(),
            sources = ?sources.iter().map(|path| path.display().to_string()).collect::<Vec<_>>(),
            "plugin module artifact collision; skipping colliding modules"
        );
        for source in sources {
            catalog.remove(&source);
        }
    }
}

/// Removes modules with unresolved relative imports until the graph is
/// stable. Iteration matters because removing one invalid module can make its
/// importers invalid in turn, while valid cyclic imports remain supported.
fn prune_unresolved_modules(catalog: &mut ModuleCatalog, plugin_id: &str) {
    loop {
        let mut invalid = Vec::new();
        for source in catalog.paths() {
            let Some(code) = catalog.code(source) else {
                continue;
            };
            let unresolved: Vec<String> = relative_module_specifiers(code)
                .into_iter()
                .filter(|specifier| resolve_module_specifier(specifier, source, catalog).is_none())
                .collect();
            if !unresolved.is_empty() {
                invalid.push((source.clone(), unresolved));
            }
        }
        if invalid.is_empty() {
            return;
        }
        for (source, unresolved) in invalid {
            tracing::warn!(
                plugin = plugin_id,
                path = %source.display(),
                imports = ?unresolved,
                "plugin module references unavailable modules; skipping"
            );
            catalog.remove(&source);
        }
    }
}

/// The cache-relative JavaScript artifact for one source module. TypeScript
/// helpers emit `.js`; Vue components gain `.js` after their `.vue` suffix;
/// JavaScript helpers keep their authored path.
fn artifact_module_path(source: &Path) -> Option<PathBuf> {
    match module_kind(source) {
        Some(ModuleKind::Component) => Some(source.with_extension("vue.js")),
        Some(ModuleKind::JavaScript) => Some(source.to_path_buf()),
        Some(ModuleKind::TypeScript) => Some(source.with_extension("js")),
        None => None,
    }
}

/// Resolves a relative module specifier against the catalog of successfully
/// prepared package modules. Explicit `.vue`, `.js`, and `.ts` files are
/// supported, plus extensionless files and directory indexes in that order.
/// An explicit `.js` specifier can also satisfy a TypeScript sibling, matching
/// TypeScript's emitted-module convention. Query/fragment suffixes and other
/// asset types are bundler features outside the no-build contract.
fn resolve_module_specifier(
    specifier: &str,
    importer: &Path,
    catalog: &ModuleCatalog,
) -> Option<PathBuf> {
    if !specifier.starts_with("./") && !specifier.starts_with("../") {
        return None;
    }
    if specifier.contains(['?', '#']) || specifier.contains('\\') || specifier.contains('\0') {
        return None;
    }
    let base = importer.parent().unwrap_or_else(|| Path::new(""));
    let resolved = normalize_relative(&base.join(specifier))?;
    if let Some(extension) = resolved
        .extension()
        .and_then(|extension| extension.to_str())
    {
        return match extension {
            "vue" if catalog.components.contains_key(&resolved) => Some(resolved),
            "js" if catalog.helpers.contains_key(&resolved) => Some(resolved),
            "ts" if catalog.helpers.contains_key(&resolved) => Some(resolved),
            "js" => {
                let typescript = resolved.with_extension("ts");
                catalog
                    .helpers
                    .contains_key(&typescript)
                    .then_some(typescript)
            }
            _ => None,
        };
    }
    for extension in ["vue", "js", "ts"] {
        let file = resolved.with_extension(extension);
        if catalog.contains(&file) {
            return Some(file);
        }
    }
    for extension in ["vue", "js", "ts"] {
        let index = resolved.join(format!("index.{extension}"));
        if catalog.contains(&index) {
            return Some(index);
        }
    }
    None
}

/// Normalizes a package-relative path without touching the filesystem.
/// Returns `None` when `..` escapes the package root or a prefix/root
/// component appears.
fn normalize_relative(path: &Path) -> Option<PathBuf> {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::Normal(part) => normalized.push(part),
            Component::ParentDir => {
                if !normalized.pop() {
                    return None;
                }
            }
            Component::Prefix(_) | Component::RootDir => return None,
        }
    }
    Some(normalized)
}

/// Builds the relative specifier from one compiled artifact to another.
/// Because the cache mirrors the package layout, the source-tree relationship
/// is preserved exactly apart from the target artifact's final extension.
fn artifact_module_specifier(importer: &Path, target: &Path) -> Option<String> {
    let target = artifact_module_path(target)?;
    let importer_dir: Vec<String> = importer
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => part.to_str().map(str::to_owned),
            _ => None,
        })
        .collect();
    let target_parts: Vec<String> = target
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => part.to_str().map(str::to_owned),
            _ => None,
        })
        .collect();
    if target_parts.is_empty() {
        return None;
    }
    let common = importer_dir
        .iter()
        .zip(target_parts.iter())
        .take_while(|(left, right)| left == right)
        .count();
    let mut specifier = String::new();
    for _ in common..importer_dir.len() {
        specifier.push_str("../");
    }
    if specifier.is_empty() {
        specifier.push_str("./");
    }
    specifier.push_str(&target_parts[common..].join("/"));
    Some(specifier)
}

/// Rewrites the narrow first-party plugin-ui surface to host resources. This
/// is intentionally not general bare-package resolution: only the documented
/// broker, tour, icon, DOM-kit and guide modules are part of the no-build
/// contract, and unsupported subpaths remain invalid instead of resolving
/// accidentally.
fn rewrite_plugin_ui_imports(code: &str, plugin_id: &str) -> String {
    FIRST_PARTY_PLUGIN_UI_SPECIFIER
        .replace_all(code, |captures: &regex::Captures<'_>| {
            let specifier = captures.name("spec").expect("spec capture").as_str();
            let module = match specifier {
                "@tiktools/plugin-ui" => "broker.js",
                "@tiktools/plugin-ui/tour" => "tour.js",
                "@tiktools/plugin-ui/icons" => "icons.js",
                "@tiktools/plugin-ui/kit" => "kit.js",
                "@tiktools/plugin-ui/guides" => "guides.js",
                "@tiktools/plugin-ui/jsx-runtime" => "jsx-runtime.js",
                _ => unreachable!("regex only captures supported plugin-ui modules"),
            };
            format!(
                "{}{}{}",
                captures.name("prefix").expect("prefix capture").as_str(),
                format!("/{plugin_id}/__tiktools/plugin-ui/{module}"),
                captures.name("suffix").expect("suffix capture").as_str()
            )
        })
        .into_owned()
}

/// Rewrites bare `vue` module specifiers to the absolute host-resource URL
/// serving the vendored runtime. Absolute paths survive the Windows WebView2
/// protocol rewrite unchanged (only scheme and host differ there).
fn rewrite_vue_imports(code: &str, plugin_id: &str) -> String {
    let target = format!("/{plugin_id}/__tiktools/vue.js");
    code.replace("from \"vue\"", &format!("from \"{target}\""))
        .replace("from 'vue'", &format!("from '{target}'"))
        .replace("import\"vue\"", &format!("import\"{target}\""))
        .replace("import'vue'", &format!("import'{target}'"))
        .replace("import \"vue\"", &format!("import \"{target}\""))
        .replace("import 'vue'", &format!("import '{target}'"))
}

/// Names the first external reference in a component, if any: `src`
/// attributes on any block, or a non-HTML template language whose engine
/// resolves includes from the filesystem.
fn external_reference_reason(descriptor: &vize_atelier_sfc::SfcDescriptor) -> Option<&'static str> {
    if let Some(template) = &descriptor.template {
        if template.src.is_some() {
            return Some("template src attribute");
        }
        if let Some(lang) = &template.lang {
            // An empty lang attribute means the HTML default to the compiler,
            // so it must not count as an external language here either.
            if !lang.trim().is_empty() && !lang.eq_ignore_ascii_case("html") {
                return Some("external template language");
            }
        }
    }
    for block in [&descriptor.script, &descriptor.script_setup]
        .into_iter()
        .flatten()
    {
        if block.src.is_some() {
            return Some("script src attribute");
        }
    }
    if descriptor.styles.iter().any(|style| style.src.is_some()) {
        return Some("style src attribute");
    }
    None
}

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

#[cfg(test)]
mod tests {
    use super::*;

    fn test_layout(root: &Path) -> StoreLayout {
        StoreLayout::new(root.join("plugins"), root.join("store"))
    }

    #[test]
    fn compiles_vue_components_into_the_cache() {
        let root =
            std::env::temp_dir().join(format!("tiktools-install-sfc-{}", std::process::id()));
        let package = root.join("plugins").join("vue-demo");
        let ui = package.join("ui").join("dist");
        fs::create_dir_all(&ui).unwrap();
        fs::write(
            ui.join("App.vue"),
            r#"<script setup>
import { ref } from 'vue'
const count = ref(0)
</script>
<template>
  <button class="flex p-4" @click="count++">{{ count }}</button>
</template>
"#,
        )
        .unwrap();
        let layout = test_layout(&root);

        assert_eq!(
            compile_installed_plugin_sfcs(&layout, "vue-demo", &package),
            1
        );
        let artifact = plugin_style_cache_dir(&layout, "vue-demo")
            .join("sfc")
            .join("ui/dist/App.vue.js");
        let js = fs::read_to_string(artifact).unwrap();
        assert!(js.contains("createElementBlock"), "{js}");

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn writes_component_style_blocks_as_sibling_artifacts() {
        let root =
            std::env::temp_dir().join(format!("tiktools-install-sfc-css-{}", std::process::id()));
        let package = root.join("plugins").join("styled-demo");
        let ui = package.join("ui").join("dist");
        fs::create_dir_all(&ui).unwrap();
        fs::write(
            ui.join("Styled.vue"),
            r#"<script setup>
import { ref } from 'vue'
const count = ref(0)
</script>
<template>
  <button class="flex p-4" @click="count++">{{ count }}</button>
</template>
<style scoped>
button { color: red; }
</style>
"#,
        )
        .unwrap();
        let layout = test_layout(&root);

        assert_eq!(
            compile_installed_plugin_sfcs(&layout, "styled-demo", &package),
            1
        );
        let css_artifact = plugin_style_cache_dir(&layout, "styled-demo")
            .join("sfc")
            .join("ui/dist/Styled.vue.css");
        let css = fs::read_to_string(&css_artifact).unwrap();
        assert!(
            css.contains("color: red") || css.contains("color:red"),
            "{css}"
        );
        let aggregate = fs::read_to_string(
            plugin_style_cache_dir(&layout, "styled-demo").join(PLUGIN_SFC_STYLE_ARTIFACT),
        )
        .unwrap();
        assert!(
            aggregate.contains("color: red") || aggregate.contains("color:red"),
            "{aggregate}"
        );

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn compiled_artifacts_resolve_vue_through_the_host_resource() {
        let root =
            std::env::temp_dir().join(format!("tiktools-install-sfc-vue-{}", std::process::id()));
        let package = root.join("plugins").join("vue-resolve");
        let ui = package.join("ui").join("dist");
        fs::create_dir_all(&ui).unwrap();
        fs::write(
            ui.join("App.vue"),
            r#"<script setup>
import { ref } from 'vue'
const count = ref(0)
</script>
<template>
  <button @click="count++">{{ count }}</button>
</template>
"#,
        )
        .unwrap();
        let layout = test_layout(&root);

        assert_eq!(
            compile_installed_plugin_sfcs(&layout, "vue-resolve", &package),
            1
        );
        let artifact = plugin_style_cache_dir(&layout, "vue-resolve")
            .join("sfc")
            .join("ui/dist/App.vue.js");
        let js = fs::read_to_string(artifact).unwrap();
        // The bare specifier cannot resolve at runtime (no import map is
        // possible under the plugin CSP), so the installer rewrites it to
        // the absolute host-resource URL of the vendored runtime.
        assert!(js.contains("/vue-resolve/__tiktools/vue.js"), "{js}");
        assert!(!js.contains("from \"vue\""), "{js}");

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn tsx_components_lower_to_the_host_vue_jsx_runtime() {
        let root =
            std::env::temp_dir().join(format!("tiktools-install-sfc-tsx-{}", std::process::id()));
        let package = root.join("plugins").join("tsx-demo");
        let ui = package.join("ui");
        fs::create_dir_all(&ui).unwrap();
        fs::write(
            ui.join("App.vue"),
            r#"<script lang="tsx">
export default {
  setup() {
    return () => <section class="card"><b>Hello</b></section>
  },
}
</script>
"#,
        )
        .unwrap();
        let layout = test_layout(&root);

        assert_eq!(
            compile_installed_plugin_sfcs(&layout, "tsx-demo", &package),
            1
        );
        let artifact = plugin_style_cache_dir(&layout, "tsx-demo")
            .join("sfc")
            .join("ui/App.vue.js");
        let js = fs::read_to_string(artifact).unwrap();
        assert!(
            js.contains("/tsx-demo/__tiktools/plugin-ui/jsx-runtime.js"),
            "{js}"
        );
        assert!(js.contains("children:"), "{js}");
        assert!(!js.contains("<section"), "{js}");

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn components_with_external_references_are_rejected() {
        let root =
            std::env::temp_dir().join(format!("tiktools-install-sfc-ext-{}", std::process::id()));
        let package = root.join("plugins").join("evil");
        fs::create_dir_all(&package).unwrap();
        // A pug template resolves includes relative to the component path,
        // reading host files into the compiled output.
        fs::write(
            package.join("Pug.vue"),
            r#"<template lang="pug">
div hello
</template>
"#,
        )
        .unwrap();
        // A src attribute pulls an arbitrary file into the bundle.
        fs::write(
            package.join("Src.vue"),
            r#"<template src="../../etc/passwd"></template>
"#,
        )
        .unwrap();
        let layout = test_layout(&root);

        assert_eq!(compile_installed_plugin_sfcs(&layout, "evil", &package), 0);
        assert!(!plugin_style_cache_dir(&layout, "evil").join("sfc").exists());

        // An empty lang attribute means HTML to the compiler, so it must not
        // be rejected as an external language.
        fs::remove_file(package.join("Pug.vue")).unwrap();
        fs::remove_file(package.join("Src.vue")).unwrap();
        fs::write(
            package.join("Fine.vue"),
            r#"<script setup>
import { ref } from 'vue'
const count = ref(0)
</script>
<template lang="">
  <button @click="count++">{{ count }}</button>
</template>
"#,
        )
        .unwrap();
        assert_eq!(compile_installed_plugin_sfcs(&layout, "evil", &package), 1);

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn component_imports_resolve_to_mirrored_artifacts() {
        let root =
            std::env::temp_dir().join(format!("tiktools-install-sfc-graph-{}", std::process::id()));
        let package = root.join("plugins").join("vue-graph");
        let components = package.join("ui").join("components");
        fs::create_dir_all(&components).unwrap();
        fs::write(
            components.join("Direct.vue"),
            r#"<template><span>direct</span></template>"#,
        )
        .unwrap();
        fs::write(
            components.join("Extensionless.vue"),
            r#"<template><span>extensionless</span></template>"#,
        )
        .unwrap();
        fs::write(
            package.join("ui").join("App.vue"),
            r#"<script setup>
import Direct from './components/Direct.vue'
import Extensionless from './components/Extensionless'
</script>
<template>
  <Direct />
  <Extensionless />
</template>
"#,
        )
        .unwrap();
        let layout = test_layout(&root);

        assert_eq!(
            compile_installed_plugin_sfcs(&layout, "vue-graph", &package),
            3
        );
        let artifact = plugin_style_cache_dir(&layout, "vue-graph")
            .join("sfc")
            .join("ui/App.vue.js");
        let js = fs::read_to_string(artifact).unwrap();
        assert!(js.contains("./components/Direct.vue.js"), "{js}");
        assert!(js.contains("./components/Extensionless.vue.js"), "{js}");
        assert!(plugin_style_cache_dir(&layout, "vue-graph")
            .join("sfc")
            .join("ui/components/Direct.vue.js")
            .is_file());

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn unavailable_component_imports_skip_the_broken_artifact() {
        let root = std::env::temp_dir().join(format!(
            "tiktools-install-sfc-missing-{}",
            std::process::id()
        ));
        let package = root.join("plugins").join("vue-missing");
        fs::create_dir_all(package.join("ui")).unwrap();
        fs::write(
            package.join("ui").join("App.vue"),
            r#"<script setup>
import Missing from './Missing.vue'
</script>
<template><Missing /></template>
"#,
        )
        .unwrap();
        let layout = test_layout(&root);

        assert_eq!(
            compile_installed_plugin_sfcs(&layout, "vue-missing", &package),
            0
        );
        assert!(!plugin_style_cache_dir(&layout, "vue-missing")
            .join("sfc")
            .join("ui/App.vue.js")
            .exists());

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn module_rewrite_covers_static_export_and_dynamic_component_imports() {
        let catalog = ModuleCatalog {
            components: BTreeMap::from([
                (
                    PathBuf::from("ui/App.vue"),
                    CompiledComponent {
                        code: String::new(),
                        css: None,
                    },
                ),
                (
                    PathBuf::from("ui/components/Child.vue"),
                    CompiledComponent {
                        code: String::new(),
                        css: None,
                    },
                ),
                (
                    PathBuf::from("ui/components/Async.vue"),
                    CompiledComponent {
                        code: String::new(),
                        css: None,
                    },
                ),
            ]),
            helpers: BTreeMap::new(),
        };
        let source = concat!(
            "import Child from './components/Child.vue';\n",
            "export { default as Reexported } from './components/Child.vue';\n",
            "const Async = () => import('./components/Async.vue');\n",
        );

        let (code, unresolved) =
            rewrite_module_imports(source, "vue-graph", Path::new("ui/App.vue"), &catalog);

        assert!(unresolved.is_empty(), "{unresolved:?}");
        assert!(code.contains("./components/Child.vue.js"), "{code}");
        assert!(code.contains("./components/Async.vue.js"), "{code}");
        assert!(!code.contains("./components/Child.vue'"), "{code}");
    }

    #[test]
    fn module_rewrite_covers_first_party_plugin_ui_imports() {
        let catalog = ModuleCatalog {
            components: BTreeMap::new(),
            helpers: BTreeMap::new(),
        };
        let source = concat!(
            "import { PluginBroker } from '@tiktools/plugin-ui';\n",
            "import { startTour } from '@tiktools/plugin-ui/tour';\n",
            "import { icon } from '@tiktools/plugin-ui/icons';\n",
            "export { renderPluginUi } from '@tiktools/plugin-ui/kit';\n",
            "const guides = () => import('@tiktools/plugin-ui/guides');\n",
            "import { jsx } from '@tiktools/plugin-ui/jsx-runtime';\n",
        );

        let (code, unresolved) =
            rewrite_module_imports(source, "vue-graph", Path::new("ui/App.vue"), &catalog);

        assert!(unresolved.is_empty(), "{unresolved:?}");
        for module in [
            "broker.js",
            "tour.js",
            "icons.js",
            "kit.js",
            "guides.js",
            "jsx-runtime.js",
        ] {
            assert!(
                code.contains(&format!("/vue-graph/__tiktools/plugin-ui/{module}")),
                "{module}: {code}"
            );
        }
        assert!(!code.contains("@tiktools/plugin-ui"), "{code}");
    }

    #[test]
    fn javascript_and_typescript_helpers_join_the_cached_module_graph() {
        let root = std::env::temp_dir().join(format!(
            "tiktools-install-sfc-helpers-{}",
            std::process::id()
        ));
        let package = root.join("plugins").join("vue-helpers");
        let helpers = package.join("ui").join("helpers");
        fs::create_dir_all(&helpers).unwrap();
        fs::write(
            helpers.join("value.ts"),
            "export const answer: number = 42\n",
        )
        .unwrap();
        fs::write(
            helpers.join("format.js"),
            "import { answer } from './value.js'\nexport const label = `answer: ${answer}`\n",
        )
        .unwrap();
        fs::write(
            package.join("ui").join("App.vue"),
            r#"<script setup>
import { label } from './helpers/format.js'
</script>
<template><span>{{ label }}</span></template>
"#,
        )
        .unwrap();
        let layout = test_layout(&root);

        assert_eq!(
            compile_installed_plugin_sfcs(&layout, "vue-helpers", &package),
            1
        );
        let cache = plugin_style_cache_dir(&layout, "vue-helpers").join("sfc");
        let app = fs::read_to_string(cache.join("ui/App.vue.js")).unwrap();
        assert!(app.contains("./helpers/format.js"), "{app}");
        let format = fs::read_to_string(cache.join("ui/helpers/format.js")).unwrap();
        assert!(format.contains("./value.js"), "{format}");
        let value = fs::read_to_string(cache.join("ui/helpers/value.js")).unwrap();
        assert!(value.contains("answer = 42"), "{value}");
        assert!(!value.contains(": number"), "{value}");

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_component_that_fails_compilation_is_unavailable_to_its_importer() {
        let root = std::env::temp_dir().join(format!(
            "tiktools-install-sfc-child-invalid-{}",
            std::process::id()
        ));
        let package = root.join("plugins").join("vue-child-invalid");
        fs::create_dir_all(package.join("ui")).unwrap();
        fs::write(
            package.join("ui").join("Child.vue"),
            r#"<template lang="pug">div unsupported</template>"#,
        )
        .unwrap();
        fs::write(
            package.join("ui").join("App.vue"),
            r#"<script setup>
import Child from './Child.vue'
</script>
<template><Child /></template>
"#,
        )
        .unwrap();
        let layout = test_layout(&root);

        assert_eq!(
            compile_installed_plugin_sfcs(&layout, "vue-child-invalid", &package),
            0
        );
        assert!(!plugin_style_cache_dir(&layout, "vue-child-invalid")
            .join("sfc")
            .join("ui/App.vue.js")
            .exists());

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn missing_or_unsupported_helper_imports_skip_the_component() {
        let root = std::env::temp_dir().join(format!(
            "tiktools-install-sfc-helper-missing-{}",
            std::process::id()
        ));
        let package = root.join("plugins").join("vue-helper-missing");
        fs::create_dir_all(package.join("ui")).unwrap();
        fs::write(
            package.join("ui").join("App.vue"),
            r#"<script setup>
import { missing } from './missing.js'
import './missing.css'
</script>
<template><span>{{ missing }}</span></template>
"#,
        )
        .unwrap();
        let layout = test_layout(&root);

        assert_eq!(
            compile_installed_plugin_sfcs(&layout, "vue-helper-missing", &package),
            0
        );
        assert!(!plugin_style_cache_dir(&layout, "vue-helper-missing")
            .join("sfc")
            .join("ui/App.vue.js")
            .exists());

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn helpers_outside_the_ui_tree_do_not_satisfy_imports() {
        let root = std::env::temp_dir().join(format!(
            "tiktools-install-sfc-helper-outside-{}",
            std::process::id()
        ));
        let package = root.join("plugins").join("vue-helper-outside");
        fs::create_dir_all(package.join("ui")).unwrap();
        fs::write(package.join("shared.js"), "export const shared = true\n").unwrap();
        fs::write(
            package.join("ui").join("App.vue"),
            r#"<script setup>
import { shared } from '../shared.js'
</script>
<template><span>{{ shared }}</span></template>
"#,
        )
        .unwrap();
        let layout = test_layout(&root);

        assert_eq!(
            compile_installed_plugin_sfcs(&layout, "vue-helper-outside", &package),
            0
        );

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn colliding_javascript_and_typescript_helpers_are_not_guessed() {
        let root = std::env::temp_dir().join(format!(
            "tiktools-install-sfc-helper-collision-{}",
            std::process::id()
        ));
        let package = root.join("plugins").join("vue-helper-collision");
        fs::create_dir_all(package.join("ui")).unwrap();
        fs::write(
            package.join("ui").join("value.js"),
            "export const value = 'js'\n",
        )
        .unwrap();
        fs::write(
            package.join("ui").join("value.ts"),
            "export const value: string = 'ts'\n",
        )
        .unwrap();
        fs::write(
            package.join("ui").join("App.vue"),
            r#"<script setup>
import { value as jsValue } from './value.js'
import { value as tsValue } from './value.ts'
</script>
<template><span>{{ jsValue }}{{ tsValue }}</span></template>
"#,
        )
        .unwrap();
        let layout = test_layout(&root);

        assert_eq!(
            compile_installed_plugin_sfcs(&layout, "vue-helper-collision", &package),
            0
        );

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn packages_without_components_compile_nothing() {
        let root =
            std::env::temp_dir().join(format!("tiktools-install-nosfc-{}", std::process::id()));
        let package = root.join("plugins").join("logic-only");
        fs::create_dir_all(&package).unwrap();
        fs::write(package.join("index.js"), "module.exports = {}").unwrap();
        let layout = test_layout(&root);

        assert_eq!(
            compile_installed_plugin_sfcs(&layout, "logic-only", &package),
            0
        );

        fs::remove_dir_all(&root).ok();
    }
}
