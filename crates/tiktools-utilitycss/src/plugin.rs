//! Per-plugin dynamic style compilation and host-document safeguards.

use std::{fs, path::PathBuf};

use utilitycss_diagnostics::Severity;

use crate::compile::compile_pipeline;
use crate::diagnostics::{error, UtilityCssError, UtilityDiagnostic};
use crate::discover::{discover_sources_with_ignores, PLUGIN_IGNORED_DIRECTORIES};

/// Inputs for per-plugin dynamic style compilation.
#[derive(Clone, Debug)]
pub struct PluginStyleInput {
    /// Plugin identifier used in diagnostics.
    pub plugin_id: String,
    /// Extraction sources inside the plugin package (html/js/ts files or directories).
    pub sources: Vec<PathBuf>,
    /// Optional authored recipe stylesheet supporting `@apply` and `@reference`.
    pub recipes: Option<PathBuf>,
    /// Optional selector scope confining every emitted rule to the plugin's own
    /// subtree, for surfaces rendered in the host document instead of an isolated
    /// iframe. Iframe-isolated plugins leave this unset: the isolation boundary
    /// already prevents collisions.
    pub scope: Option<String>,
}

/// Result of compiling one plugin's dynamic styles.
#[derive(Clone, Debug)]
pub struct PluginStyleBuild {
    /// Compiled stylesheet for the plugin's isolated document.
    pub css: String,
    /// Content fingerprint covering every input and the compiler configuration: the cache
    /// is valid exactly when a recomputation produces the same fingerprint.
    pub fingerprint: String,
    /// Non-fatal diagnostics collected during compilation.
    pub diagnostics: Vec<UtilityDiagnostic>,
}

/// Compiles the dynamic utility styles of one plugin package.
///
/// Plugins run inside sandboxed iframe documents, so no selector scoping is applied: the
/// isolation boundary already prevents collisions. Compilation covers the plugin's declared
/// sources plus its optional recipe stylesheet, layered over the same utility registry the
/// host uses, so plugin-authored classes behave exactly like host recipes.
pub fn compile_plugin_styles(
    input: &PluginStyleInput,
) -> Result<PluginStyleBuild, UtilityCssError> {
    if input.sources.is_empty() {
        return Err(error(format!(
            "plugin {} declares no style extraction sources",
            input.plugin_id
        )));
    }
    for source in &input.sources {
        if !source.exists() {
            return Err(error(format!(
                "plugin {} style source {} does not exist",
                input.plugin_id,
                source.display()
            )));
        }
    }
    let boundary = input.sources.first().map(|path| path.as_path());
    let build = compile_pipeline(
        &input.sources,
        input.recipes.as_deref(),
        &[],
        boundary,
        PLUGIN_IGNORED_DIRECTORIES,
        input.scope.as_deref(),
        &[],
    )
    .map_err(|cause| error(format!("plugin {}: {cause}", input.plugin_id)))?;
    let errors: Vec<String> = build
        .diagnostics
        .iter()
        .filter(|diagnostic| matches!(diagnostic.severity, Severity::Error))
        .map(|diagnostic| diagnostic.text.clone())
        .collect();
    if !errors.is_empty() {
        return Err(error(format!(
            "plugin {}: {}",
            input.plugin_id,
            errors.join(
                "
"
            )
        )));
    }
    if input.scope.is_some() {
        if let Some(reason) = host_scoped_css_restriction(&build.css) {
            return Err(error(format!(
                "plugin {}: host-scoped styles {reason}",
                input.plugin_id
            )));
        }
    }
    Ok(PluginStyleBuild {
        css: build.css,
        fingerprint: plugin_style_fingerprint(input)?,
        diagnostics: build.diagnostics,
    })
}

/// Conservative host-document guard. Scoped plugin CSS is injected into the
/// privileged host document rather than a network-less iframe, so even a
/// local-looking `url()` has no safe asset meaning there. Global-namespace CSS
/// features are rejected as well: selector scoping cannot stop one plugin's
/// keyframes, layer ordering, font face or custom-property registration from
/// affecting the host and other plugins. String literals can false-positive
/// here; that is deliberate fail-closed behavior for the narrow host-rendered
/// surface, not a general CSS parser contract.
fn host_scoped_css_restriction(css: &str) -> Option<String> {
    let lowercase = css.to_ascii_lowercase();
    for token in ["url(", "image-set(", "@import", "-moz-binding", "behavior:"] {
        if lowercase.contains(token) {
            return Some(format!("cannot load external resources ({token})"));
        }
    }
    for token in [
        "@keyframes",
        "@-webkit-keyframes",
        "@-moz-keyframes",
        "@font-face",
        "@font-feature-values",
        "@property",
        "@counter-style",
        "@layer",
        "@namespace",
        "@page",
        "@position-try",
        "@scope",
        "@viewport",
    ] {
        if lowercase.contains(token) {
            return Some(format!("cannot use document-global CSS ({token})"));
        }
    }
    None
}

/// Computes the cache fingerprint for one plugin's style inputs: every source file's
/// contents, the optional recipes file, and a format version constant, folded with FNV-1a.
pub(crate) fn plugin_style_fingerprint(
    input: &PluginStyleInput,
) -> Result<String, UtilityCssError> {
    const FORMAT_VERSION: u64 = 1;
    let mut hash = 0xcbf2_9ce4_8422_2325_u64 ^ FORMAT_VERSION;
    let mut fold = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    let mut files = discover_sources_with_ignores(&input.sources, PLUGIN_IGNORED_DIRECTORIES)?;
    files.sort();
    for file in files {
        let content =
            fs::read(&file).map_err(|io| error(format!("cannot read {}: {io}", file.display())))?;
        fold(file.to_string_lossy().as_bytes());
        fold(&content);
    }
    if let Some(recipes) = &input.recipes {
        let content = fs::read(recipes)
            .map_err(|io| error(format!("cannot read {}: {io}", recipes.display())))?;
        fold(recipes.to_string_lossy().as_bytes());
        fold(&content);
    }
    fold(input.scope.as_deref().unwrap_or("").as_bytes());
    Ok(format!("{hash:016x}"))
}
