//! Post-installation Vue SFC compilation through the embedded vize compiler.
//!
//! Plugin packages author interfaces as `.vue` single-file components. At install
//! time each compiles to plain JavaScript through the same vize toolchain the host
//! uses for linting and type checking, so plugin runtime execution needs no compiler,
//! no transpiler and no eval — the iframe loads static JavaScript. Compilation
//! failures degrade exactly like style failures: the activation already committed,
//! so the plugin installs without the broken component and the warning names the cause.

use std::fs;
use std::path::Path;

use vize_atelier_sfc::{compile_sfc, parse_sfc, SfcCompileOptions, SfcParseOptions};

use crate::layout::StoreLayout;
use crate::styles::plugin_style_cache_dir;

/// Compiles every `.vue` component of one installed package into the store cache.
///
/// Layout mirrors the package structure under `sfc/`: `ui/dist/App.vue` compiles to
/// `sfc/ui/dist/App.vue.js`, so the renderer resolves components by their package
/// path. Returns the number of components compiled.
pub fn compile_installed_plugin_sfcs(layout: &StoreLayout, plugin_id: &str, install_dir: &Path) -> usize {
    compile_plugin_sfcs_into(&plugin_style_cache_dir(layout, plugin_id), plugin_id, install_dir)
}

/// Compiles every `.vue` component under `install_dir` into `cache_dir`'s
/// `sfc/` mirror. Split from the installed-plugin wrapper so development
/// staging can target a cache that travels with the plugin directory.
pub fn compile_plugin_sfcs_into(cache_dir: &Path, plugin_id: &str, install_dir: &Path) -> usize {
    let mut sources = Vec::new();
    collect_vue_files(install_dir, &mut sources);
    let mut compiled = 0;
    for source in sources {
        let relative = match source.strip_prefix(install_dir) {
            Ok(relative) => relative,
            Err(_) => continue,
        };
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
        let code = rewrite_vue_imports(&result.code, plugin_id);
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
            let css_target = target.with_extension("css");
            if let Err(cause) = fs::write(&css_target, css) {
                tracing::warn!(plugin = plugin_id, path = %css_target.display(), %cause, "plugin sfc style artifact write failed");
            }
        }
    }
    compiled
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
    for block in [&descriptor.script, &descriptor.script_setup].into_iter().flatten() {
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
            if entry.file_name().to_str().is_some_and(|name| IGNORED.contains(&name)) {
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
        let root = std::env::temp_dir().join(format!("tiktools-install-sfc-{}", std::process::id()));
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

        assert_eq!(compile_installed_plugin_sfcs(&layout, "vue-demo", &package), 1);
        let artifact = plugin_style_cache_dir(&layout, "vue-demo")
            .join("sfc")
            .join("ui/dist/App.vue.js");
        let js = fs::read_to_string(artifact).unwrap();
        assert!(js.contains("createElementBlock"), "{js}");

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn writes_component_style_blocks_as_sibling_artifacts() {
        let root = std::env::temp_dir().join(format!("tiktools-install-sfc-css-{}", std::process::id()));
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

        assert_eq!(compile_installed_plugin_sfcs(&layout, "styled-demo", &package), 1);
        let css_artifact = plugin_style_cache_dir(&layout, "styled-demo")
            .join("sfc")
            .join("ui/dist/Styled.vue.css");
        let css = fs::read_to_string(&css_artifact).unwrap();
        assert!(css.contains("color: red") || css.contains("color:red"), "{css}");

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn compiled_artifacts_resolve_vue_through_the_host_resource() {
        let root = std::env::temp_dir().join(format!("tiktools-install-sfc-vue-{}", std::process::id()));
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

        assert_eq!(compile_installed_plugin_sfcs(&layout, "vue-resolve", &package), 1);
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
        let root = std::env::temp_dir().join(format!("tiktools-install-sfc-ext-{}", std::process::id()));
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
    fn packages_without_components_compile_nothing() {
        let root = std::env::temp_dir().join(format!("tiktools-install-nosfc-{}", std::process::id()));
        let package = root.join("plugins").join("logic-only");
        fs::create_dir_all(&package).unwrap();
        fs::write(package.join("index.js"), "module.exports = {}").unwrap();
        let layout = test_layout(&root);

        assert_eq!(compile_installed_plugin_sfcs(&layout, "logic-only", &package), 0);

        fs::remove_dir_all(&root).ok();
    }
}
