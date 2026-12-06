//! Post-installation Vue SFC compilation through the embedded vize compiler.
//!
//! Plugin packages author interfaces as `.vue` single-file components. At install
//! time each compiles to plain JavaScript through the same vize toolchain the host
//! uses for linting and type checking, so plugin runtime execution needs no compiler,
//! no transpiler and no eval — the iframe loads static JavaScript. Compilation
//! failures degrade exactly like style failures: the activation already committed,
//! so the plugin installs without the broken component and the warning names the cause.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use vize_atelier_sfc::{SfcCompileOptions, SfcParseOptions, compile_sfc, parse_sfc};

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
    collect_vue_files(install_dir, &mut sources);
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
    let mut vue_paths = BTreeSet::new();
    for source in sources {
        let Ok(relative) = source.strip_prefix(install_dir) else {
            continue;
        };
        let relative = relative.to_path_buf();
        vue_paths.insert(relative.clone());
        relatives.push((source, relative));
    }
    let has_components = !relatives.is_empty();
    let mut component_styles = String::new();
    let mut compiled = 0;
    for (source, relative) in relatives {
        let content = match fs::read_to_string(&source) {
            Ok(content) => content,
            Err(cause) => {
                tracing::warn!(plugin = plugin_id, path = %source.display(), %cause, "plugin sfc read failed");
                continue;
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
                continue;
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
            continue;
        }
        let result = match compile_sfc(&descriptor, SfcCompileOptions::default()) {
            Ok(result) => result,
            Err(cause) => {
                tracing::warn!(plugin = plugin_id, path = %relative.display(), error = ?cause, "plugin sfc compile failed");
                continue;
            }
        };
        // The import map is unavailable inside the strict plugin CSP (inline
        // scripts are blocked), so compiled artifacts cannot resolve the bare
        // `vue` specifier at runtime. Rewrite it to the absolute host-resource
        // URL — resolution is a build-time concern and the installer is the
        // build system for these artifacts. Both quote styles appear: vize
        // emits double quotes while re-emitted user code may keep single ones.
        let (code, unresolved_imports) =
            rewrite_module_imports(&result.code, plugin_id, &relative, &vue_paths);
        if !unresolved_imports.is_empty() {
            tracing::warn!(
                plugin = plugin_id,
                path = %relative.display(),
                imports = ?unresolved_imports,
                "plugin sfc references unavailable components; skipping"
            );
            continue;
        }
        // compile_sfc can return partial output alongside error diagnostics (a broken
        // template yields script-only code with no render function); treat diagnostics
        // as failure rather than caching a hollow component.
        if !result.errors.is_empty() {
            tracing::warn!(plugin = plugin_id, path = %relative.display(), errors = ?result.errors, "plugin sfc compile failed");
            continue;
        }
        let target = cache_dir
            .join("sfc")
            .join(relative)
            .with_extension("vue.js");
        if let Some(parent) = target.parent() {
            if let Err(cause) = fs::create_dir_all(parent) {
                tracing::warn!(plugin = plugin_id, %cause, "plugin sfc cache creation failed");
                continue;
            }
        }
        match fs::write(&target, &code) {
            Ok(()) => compiled += 1,
            Err(cause) => {
                tracing::warn!(plugin = plugin_id, path = %target.display(), %cause, "plugin sfc artifact write failed");
            }
        }
        // `<style>` blocks do not ride inside the JavaScript payload — vize hands
        // them back separately, so they need their own artifact or the component
        // renders unstyled.
        if let Some(css) = &result.css {
            component_styles.push_str(css.trim_end());
            component_styles.push('\n');
            let css_target = target.with_extension("css");
            if let Err(cause) = fs::write(&css_target, css) {
                tracing::warn!(plugin = plugin_id, path = %css_target.display(), %cause, "plugin sfc style artifact write failed");
            }
        }
    }
    // Plugin HTML cannot know which components carry `<style>` blocks, and a
    // strict CSP forbids the runtime insertion vize's browser build would use
    // in a bundler-less setup. The installer therefore aggregates every block
    // into one deterministic artifact the page can link once.
    if has_components {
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

/// Rewrites runtime module specifiers in one compiled artifact. Bare `vue`
/// resolves to the vendored host runtime, while relative `.vue` imports
/// resolve to the mirrored `.vue.js` artifacts produced by this compilation.
/// Returns specifiers that unambiguously name unavailable Vue components.
fn rewrite_module_imports(
    code: &str,
    plugin_id: &str,
    importer: &Path,
    vue_paths: &BTreeSet<PathBuf>,
) -> (String, Vec<String>) {
    let code = rewrite_vue_imports(code, plugin_id);
    let mut unresolved = BTreeSet::new();
    let rewritten = RELATIVE_MODULE_SPECIFIER
        .replace_all(&code, |captures: &regex::Captures<'_>| {
            let specifier = captures.name("spec").expect("spec capture").as_str();
            let Some(target) = resolve_vue_specifier(specifier, importer, vue_paths) else {
                if names_vue_file(specifier) {
                    unresolved.insert(specifier.to_owned());
                }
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

/// Whether a module specifier explicitly names a `.vue` file. Extensionless
/// specifiers stay quiet when no component matches because they may just as
/// well name ordinary JavaScript modules.
fn names_vue_file(specifier: &str) -> bool {
    specifier
        .split(['?', '#'])
        .next()
        .is_some_and(|path| path.ends_with(".vue"))
}

/// Resolves a relative module specifier against the package-relative Vue
/// sources collected before compilation. Both direct `.vue` files and the
/// ordinary extensionless/`index.vue` component forms are supported. Query
/// and fragment suffixes are bundler concepts and are intentionally dropped.
fn resolve_vue_specifier(
    specifier: &str,
    importer: &Path,
    vue_paths: &BTreeSet<PathBuf>,
) -> Option<PathBuf> {
    if !specifier.starts_with("./") && !specifier.starts_with("../") {
        return None;
    }
    let raw_path = specifier
        .split(['?', '#'])
        .next()?;
    let base = importer.parent().unwrap_or_else(|| Path::new(""));
    let resolved = normalize_relative(&base.join(raw_path))?;
    if raw_path.ends_with(".vue") {
        return vue_paths.contains(&resolved).then_some(resolved);
    }
    if resolved.extension().is_none() {
        let file = resolved.with_extension("vue");
        if vue_paths.contains(&file) {
            return Some(file);
        }
        let index = resolved.join("index.vue");
        if vue_paths.contains(&index) {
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
/// Because the cache mirrors the package layout and every target only gains a
/// final `.js`, the source-tree relationship is preserved exactly.
fn artifact_module_specifier(importer: &Path, target: &Path) -> Option<String> {
    let target = target.with_extension("vue.js");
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

/// Collects `.vue` files under one directory in deterministic order, skipping
/// dependency and VCS directories.
fn collect_vue_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    const IGNORED: &[&str] = &[".devcache", ".git", "node_modules", "target"];
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            if entry
                .file_name()
                .to_str()
                .is_some_and(|name| IGNORED.contains(&name))
            {
                continue;
            }
            collect_vue_files(&path, out);
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("vue") {
            out.push(path);
        }
    }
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
        assert!(
            plugin_style_cache_dir(&layout, "vue-graph")
                .join("sfc")
                .join("ui/components/Direct.vue.js")
                .is_file()
        );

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
        assert!(
            !plugin_style_cache_dir(&layout, "vue-missing")
                .join("sfc")
                .join("ui/App.vue.js")
                .exists()
        );

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn module_rewrite_covers_static_export_and_dynamic_component_imports() {
        let vue_paths = BTreeSet::from([
            PathBuf::from("ui/App.vue"),
            PathBuf::from("ui/components/Child.vue"),
            PathBuf::from("ui/components/Async.vue"),
        ]);
        let source = concat!(
            "import Child from './components/Child.vue';\n",
            "export { default as Reexported } from './components/Child.vue';\n",
            "const Async = () => import('./components/Async.vue');\n",
        );

        let (code, unresolved) =
            rewrite_module_imports(source, "vue-graph", Path::new("ui/App.vue"), &vue_paths);

        assert!(unresolved.is_empty(), "{unresolved:?}");
        assert!(code.contains("./components/Child.vue.js"), "{code}");
        assert!(code.contains("./components/Async.vue.js"), "{code}");
        assert!(!code.contains("./components/Child.vue'"), "{code}");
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
