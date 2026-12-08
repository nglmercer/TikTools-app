//! Compilation pipeline: discovery, candidate injection, stylesheet layers.

use std::{
    fs,
    path::{Path, PathBuf},
};

use utilitycss_compiler::{Compiler, CompilerConfig, SourceInput};
use utilitycss_span::SourceId;
use utilitycss_stylesheet::{
    extract_build_directives, transform_stylesheet, ReferenceStylesheet, StylesheetInput,
};

use crate::diagnostics::{collect_diagnostics, error, UtilityBuild, UtilityCssError};
use crate::discover::{discover_sources_with_excludes, IGNORED_DIRECTORIES};
use crate::extract::{
    extract_static_candidates, semantic_recipe_classes, without_css_comments, StaticExtractionMode,
};

pub(crate) fn contains_import_at_rule(content: &str) -> bool {
    let content = without_css_comments(content);
    let bytes = content.as_bytes();
    let mut cursor = 0;
    let mut quote = None;
    while cursor < bytes.len() {
        let byte = bytes[cursor];
        if let Some(active_quote) = quote {
            if byte == b'\\' {
                cursor += 2;
                continue;
            }
            if byte == active_quote {
                quote = None;
            }
            cursor += 1;
            continue;
        }
        if matches!(byte, b'\'' | b'"') {
            quote = Some(byte);
            cursor += 1;
            continue;
        }
        if byte == b'@' {
            let keyword = b"import";
            let start = cursor + 1;
            let end = start + keyword.len();
            if end <= bytes.len()
                && bytes[start..end]
                    .iter()
                    .zip(keyword)
                    .all(|(actual, expected)| actual.to_ascii_lowercase() == *expected)
            {
                let boundary = bytes.get(end).is_none_or(|next| {
                    !(next.is_ascii_alphanumeric() || matches!(next, b'_' | b'-'))
                });
                if boundary {
                    return true;
                }
            }
        }
        cursor += 1;
    }
    false
}
fn normalize_line_endings(content: String) -> String {
    content.replace("\r\n", "\n").replace('\r', "\n")
}

/// Compiles all discovered source files into one deterministic utility stylesheet.
///
/// Diagnostics at `error` severity make the build fail because they mean an
/// explicit candidate could not be lowered safely. Warnings remain available
/// to the caller for reporting.
/// Concatenated stylesheets share one byte stream, so a byte order mark is only valid at
/// the very start of the output. Upstream re-emits the mark for single-file round trips;
/// every stylesheet after the first must drop it or it becomes part of a selector.
fn strip_leading_bom(css: &str) -> &str {
    css.strip_prefix('\u{feff}').unwrap_or(css)
}

/// Resolves `@reference` directives of one stylesheet into compile-time inputs, recursively.
///
/// Paths resolve relative to the referring file. Cycles, chains deeper than 32, and missing
/// files are hard errors: silently ignoring any of them would compile a stylesheet missing
/// the composition inputs its author declared.
/// Reference resolution with an optional confinement boundary: every resolved path must
/// canonicalize inside `boundary`. Plugin packages are untrusted input, so compilation for
/// them always passes one; host recipes resolve repository-wide and pass none.
fn resolve_references(
    path: &std::path::Path,
    content: &str,
    visiting: &mut Vec<std::path::PathBuf>,
    resolved: &mut std::collections::BTreeSet<std::path::PathBuf>,
    boundary: Option<&std::path::Path>,
) -> Result<Vec<ReferenceStylesheet>, UtilityCssError> {
    const MAX_REFERENCE_DEPTH: usize = 32;
    if visiting.len() >= MAX_REFERENCE_DEPTH {
        return Err(error(format!(
            "{}: @reference chain exceeds the maximum depth of {MAX_REFERENCE_DEPTH}",
            path.display()
        )));
    }
    let mut references = Vec::new();
    // An invalid directive must not silently drop the valid ones: surface the error.
    let directives = extract_build_directives(content).map_err(|cause| {
        error(format!(
            "{}: invalid build directive: {cause}",
            path.display()
        ))
    })?;
    let base = path
        .parent()
        .map_or_else(|| std::path::Path::new("."), |parent| parent);
    for reference in directives.references {
        let candidate = base.join(&reference);
        let resolved_path = std::fs::canonicalize(&candidate).map_err(|cause| {
            error(format!(
                "{}: cannot resolve @reference {reference}: {cause}",
                path.display()
            ))
        })?;
        if let Some(boundary) = boundary {
            let confined =
                std::fs::canonicalize(boundary).unwrap_or_else(|_| boundary.to_path_buf());
            if !resolved_path.starts_with(&confined) {
                return Err(error(format!(
                    "{}: @reference {reference} escapes the compilation boundary",
                    path.display()
                )));
            }
        }
        if visiting.contains(&resolved_path) {
            return Err(error(format!(
                "{}: circular @reference chain through {reference}",
                path.display()
            )));
        }
        if !resolved.insert(resolved_path.clone()) {
            continue;
        }
        let reference_content = std::fs::read_to_string(&resolved_path).map_err(|cause| {
            error(format!(
                "{}: cannot read @reference {reference}: {cause}",
                path.display()
            ))
        })?;
        visiting.push(resolved_path.clone());
        let nested = resolve_references(
            &resolved_path,
            &reference_content,
            visiting,
            resolved,
            boundary,
        )?;
        visiting.pop();
        references.extend(nested);
        references.push(ReferenceStylesheet {
            source: SourceId::new(resolved_path.to_string_lossy().into_owned()),
            content: reference_content,
        });
    }
    Ok(references)
}

/// Builds stylesheet input with its `@reference` composition inputs resolved.
fn stylesheet_input_with_references(
    path: &std::path::Path,
    content: String,
    boundary: Option<&std::path::Path>,
) -> Result<StylesheetInput, UtilityCssError> {
    let id = path.to_string_lossy().into_owned();
    let mut visiting = vec![std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())];
    let mut resolved = std::collections::BTreeSet::new();
    let references = resolve_references(path, &content, &mut visiting, &mut resolved, boundary)?;
    Ok(StylesheetInput::new(SourceId::new(id.clone()), content)
        .with_path(id)
        .with_references(references))
}

pub fn compile_inputs(inputs: &[PathBuf]) -> Result<UtilityBuild, UtilityCssError> {
    compile_inputs_with_stylesheet(inputs, None)
}

/// Compiles source utilities and prepends one authored stylesheet transformed by `@apply`.
///
/// The authored stylesheet is the semantic-recipe layer: its selectors are preserved, while each
/// `@apply` directive is expanded through the same Rust utility and variant registry used by
/// direct class candidates. Generated utility rules are appended after the authored recipes.
pub fn compile_inputs_with_stylesheet(
    inputs: &[PathBuf],
    stylesheet: Option<&Path>,
) -> Result<UtilityBuild, UtilityCssError> {
    compile_inputs_with_stylesheets(inputs, stylesheet, &[])
}

/// Compiles source utilities with authored stylesheets in explicit cascade positions.
///
/// The pre-stylesheet is the semantic-recipe layer and is emitted before generated utility
/// rules. Post-stylesheets are emitted after generated utility rules in argument order, which
/// preserves native normalization and integration overrides without bypassing the Rust
/// stylesheet transformer.
pub fn compile_inputs_with_stylesheets(
    inputs: &[PathBuf],
    stylesheet: Option<&Path>,
    post_stylesheets: &[PathBuf],
) -> Result<UtilityBuild, UtilityCssError> {
    compile_pipeline(
        inputs,
        stylesheet,
        post_stylesheets,
        None,
        IGNORED_DIRECTORIES,
        None,
        &[],
    )
}

/// Like [`compile_inputs_with_stylesheets`], but source files under every
/// excluded path are not scanned, so overlapping bundle roots stay disjoint.
pub fn compile_inputs_with_stylesheets_and_excludes(
    inputs: &[PathBuf],
    stylesheet: Option<&Path>,
    post_stylesheets: &[PathBuf],
    excludes: &[PathBuf],
) -> Result<UtilityBuild, UtilityCssError> {
    compile_pipeline(
        inputs,
        stylesheet,
        post_stylesheets,
        None,
        IGNORED_DIRECTORIES,
        None,
        excludes,
    )
}

/// Full compilation pipeline behind every public entry point: `boundary` confines
/// `@reference` resolution (plugin packages pass their install root; host compilation
/// passes none), and `ignored` selects the directory ignore list (plugins keep `dist`
/// because packaged webview interfaces live in `ui/dist`).
pub(crate) fn compile_pipeline(
    inputs: &[PathBuf],
    stylesheet: Option<&Path>,
    post_stylesheets: &[PathBuf],
    boundary: Option<&Path>,
    ignored: &[&str],
    scope: Option<&str>,
    excludes: &[PathBuf],
) -> Result<UtilityBuild, UtilityCssError> {
    let files = discover_sources_with_excludes(inputs, ignored, excludes)?;
    let stylesheet_content = stylesheet
        .map(|path| {
            fs::read_to_string(path)
                .map_err(|io| error(format!("cannot read {}: {io}", path.display())))
                .map(normalize_line_endings)
        })
        .transpose()?;
    let mut post_contents = Vec::new();
    for path in post_stylesheets {
        let content = fs::read_to_string(path)
            .map_err(|io| error(format!("cannot read {}: {io}", path.display())))
            .map(normalize_line_endings)?;
        if contains_import_at_rule(&content) {
            return Err(error(format!(
                "cannot use @import in post-stylesheet {}: imports are only valid before generated rules",
                path.display()
            )));
        }
        post_contents.push((path, content));
    }
    let recipe_classes = stylesheet_content
        .as_deref()
        .map(semantic_recipe_classes)
        .unwrap_or_default();
    let config = match scope {
        Some(scope) => CompilerConfig::new().with_scope(scope),
        None => CompilerConfig::new(),
    };
    let mut compiler = Compiler::new(config);
    for file in &files {
        let content = fs::read_to_string(file)
            .map_err(|io| error(format!("cannot read {}: {io}", file.display())))?;
        let id = file.to_string_lossy().into_owned();
        let input = SourceInput::new(SourceId::new(id.clone()), content).with_path(id);
        let extraction_mode = match file.extension().and_then(|extension| extension.to_str()) {
            Some("html" | "htm" | "vue" | "svelte") => {
                StaticExtractionMode::ClassAttributesAndConstants
            }
            _ => StaticExtractionMode::ConstantsOnly,
        };
        let mut candidates = extract_static_candidates(input.content(), extraction_mode);
        candidates.retain(|candidate| !recipe_classes.contains(candidate.raw()));
        compiler
            .update_source_with_candidates(input, candidates)
            .map_err(|compile| error(format!("{}: {compile}", file.display())))?;
    }
    let output = compiler.build();
    let mut errors = Vec::new();
    let mut diagnostics = Vec::new();
    collect_diagnostics(output.diagnostics().iter(), &mut diagnostics, &mut errors);

    let mut css = output.css().to_owned();
    if let Some((path, content)) = stylesheet.zip(stylesheet_content) {
        let input = stylesheet_input_with_references(path, content, boundary)?;
        let transformed = transform_stylesheet(&mut compiler, input);
        collect_diagnostics(transformed.diagnostics(), &mut diagnostics, &mut errors);
        if errors.is_empty() {
            css = format!("{}\n{css}", strip_leading_bom(transformed.css().trim_end()));
        }
    }
    for (path, content) in post_contents {
        let input = stylesheet_input_with_references(path, content, boundary)?;
        let transformed = transform_stylesheet(&mut compiler, input);
        collect_diagnostics(transformed.diagnostics(), &mut diagnostics, &mut errors);
        if errors.is_empty() {
            css = format!("{css}\n{}", strip_leading_bom(transformed.css().trim_end()));
        }
    }
    if !errors.is_empty() {
        return Err(error(errors.join("\n")));
    }
    let stats = output.stats();
    Ok(UtilityBuild {
        css,
        diagnostics,
        sources: stats.sources_scanned(),
        candidates: stats.unique_candidates(),
        rules: stats.rules_generated(),
    })
}
