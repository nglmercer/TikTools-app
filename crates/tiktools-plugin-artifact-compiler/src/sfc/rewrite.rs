//! Import rewriting for compiled plugin modules.

use super::*;

/// Rewrites runtime module specifiers in one compiled artifact. Bare `vue`
/// resolves to the vendored host runtime, while relative component/helper
/// imports resolve to the mirrored artifacts produced by this compilation.
/// Every unresolved relative static import is reported: leaving it unchanged
/// would cache a module the browser cannot execute.
pub(super) fn rewrite_module_imports(
    code: &str,
    _plugin_id: &str,
    importer: &Path,
    catalog: &ModuleCatalog,
) -> (String, Vec<String>) {
    let mut unresolved = BTreeSet::new();
    let rewritten = RELATIVE_MODULE_SPECIFIER
        .replace_all(code, |captures: &regex::Captures<'_>| {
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
    // Host resources are rewritten only after package-relative resolution:
    // their transport-independent specifiers are themselves `../`-relative
    // inside `__tiktools`, but they must never be interpreted as source-tree
    // module references.
    let rewritten = rewrite_vue_imports(&rewritten, importer);
    let rewritten = rewrite_plugin_ui_imports(&rewritten, importer);
    (rewritten, unresolved.into_iter().collect())
}

pub(super) fn relative_module_specifiers(code: &str) -> Vec<String> {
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
pub(super) fn retain_reachable_modules(catalog: &mut ModuleCatalog) {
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
pub(super) fn remove_artifact_collisions(catalog: &mut ModuleCatalog, plugin_id: &str) {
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
pub(super) fn prune_unresolved_modules(catalog: &mut ModuleCatalog, plugin_id: &str) {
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
pub(super) fn artifact_module_path(source: &Path) -> Option<PathBuf> {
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
pub(super) fn resolve_module_specifier(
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
pub(super) fn normalize_relative(path: &Path) -> Option<PathBuf> {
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
pub(super) fn artifact_module_specifier(importer: &Path, target: &Path) -> Option<String> {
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

/// Returns the module specifier from one mirrored artifact back to a resource
/// at the root of `__tiktools/`. Artifacts always live below the cache's extra
/// `sfc/` directory, so the importer's package depth plus that root determines
/// how many `..` segments are needed. Keeping the URL relative is important:
/// package entrypoints load host resources through transport-specific prefixes
/// (`/__plugins/<token>/...` on local-web, custom protocols on desktop), and an
/// absolute compiled URL would make the browser load a second copy of the Vue
/// runtime even though both responses serve the same bytes.
fn host_resource_specifier(importer: &Path, target: &str) -> String {
    let package_depth = importer
        .parent()
        .map(|parent| {
            parent
                .components()
                .filter(|component| matches!(component, Component::Normal(_)))
                .count()
        })
        .unwrap_or(0);
    let depth = package_depth + 1;
    format!("{}{}", "../".repeat(depth), target)
}

/// Rewrites the narrow first-party plugin-ui surface to host resources. This
/// is intentionally not general bare-package resolution: only the documented
/// broker, tour, icon, DOM-kit and guide modules are part of the no-build
/// contract, and unsupported subpaths remain invalid instead of resolving
/// accidentally.
pub(super) fn rewrite_plugin_ui_imports(code: &str, importer: &Path) -> String {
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
            let prefix = captures.name("prefix").expect("prefix capture").as_str();
            let suffix = captures.name("suffix").expect("suffix capture").as_str();
            let target = host_resource_specifier(importer, &format!("plugin-ui/{module}"));
            format!("{prefix}{target}{suffix}")
        })
        .into_owned()
}

/// Rewrites bare `vue` module specifiers to the vendored runtime through the
/// same host-resource base package entrypoints use. This keeps one browser
/// module identity for Vue across the entrypoint and compiled artifacts.
pub(super) fn rewrite_vue_imports(code: &str, importer: &Path) -> String {
    let target = host_resource_specifier(importer, "vue.js");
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
pub(super) fn external_reference_reason(
    descriptor: &vize_atelier_sfc::SfcDescriptor,
) -> Option<&'static str> {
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
