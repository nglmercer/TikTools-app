//! Build-time utility CSS compilation for TikTools browser surfaces.
//!
//! The compiler stays in Rust and the filesystem is deliberately outside the
//! upstream compiler facade: this crate only discovers deterministic source
//! files, feeds their bytes to `utilitycss-compiler`, and serializes the result.

#![forbid(unsafe_code)]

use std::{
    fmt, fs,
    path::{Path, PathBuf},
};

use utilitycss_compiler::{CandidateInput, Compiler, CompilerConfig, SourceInput};
use utilitycss_diagnostics::Severity;
use utilitycss_span::SourceId;

const SOURCE_EXTENSIONS: &[&str] = &["html", "htm", "js", "jsx", "ts", "tsx", "vue", "svelte"];
const IGNORED_DIRECTORIES: &[&str] = &[".git", "dist", "node_modules", "target"];

/// One formatted compiler diagnostic, already source-qualified when possible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UtilityDiagnostic {
    pub severity: Severity,
    pub text: String,
}

/// Compiler output plus formatted non-fatal diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UtilityBuild {
    pub css: String,
    pub diagnostics: Vec<UtilityDiagnostic>,
    pub sources: usize,
    pub candidates: usize,
    pub rules: usize,
}

/// Error returned by source discovery, IO, or compiler input validation.
#[derive(Debug)]
pub struct UtilityCssError(String);

impl fmt::Display for UtilityCssError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for UtilityCssError {}

fn error(message: impl Into<String>) -> UtilityCssError {
    UtilityCssError(message.into())
}

fn severity_name(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Note => "note",
        Severity::Help => "help",
    }
}

fn supported_source(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| SOURCE_EXTENSIONS.contains(&extension))
}

fn discover_input(path: &Path, files: &mut Vec<PathBuf>) -> Result<(), UtilityCssError> {
    if path.is_file() {
        if supported_source(path) {
            files.push(path.to_path_buf());
        }
        return Ok(());
    }
    if !path.is_dir() {
        return Err(error(format!(
            "utility CSS input does not exist: {}",
            path.display()
        )));
    }
    let mut entries = fs::read_dir(path)
        .map_err(|io| {
            error(format!(
                "cannot read utility CSS input {}: {io}",
                path.display()
            ))
        })?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|io| {
            error(format!(
                "cannot read utility CSS input {}: {io}",
                path.display()
            ))
        })?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let child = entry.path();
        if child.is_dir()
            && child
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| IGNORED_DIRECTORIES.contains(&name))
        {
            continue;
        }
        discover_input(&child, files)?;
    }
    Ok(())
}

/// Discovers supported source files under every input path in deterministic order.
pub fn discover_sources(inputs: &[PathBuf]) -> Result<Vec<PathBuf>, UtilityCssError> {
    let mut files = Vec::new();
    for input in inputs {
        discover_input(input, &mut files)?;
    }
    files.sort();
    files.dedup();
    Ok(files)
}

fn push_token_candidates(
    content: &str,
    start: usize,
    end: usize,
    candidates: &mut Vec<CandidateInput>,
) {
    let mut cursor = start;
    while cursor < end {
        while cursor < end && content.as_bytes()[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        let token_start = cursor;
        while cursor < end && !content.as_bytes()[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if token_start < cursor {
            let raw = &content[token_start..cursor];
            if let Some(span) = utilitycss_span::Span::new(token_start as u32, cursor as u32) {
                candidates.push(CandidateInput::new(raw, span));
            }
        }
    }
}

fn attribute_boundary(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b':')
}

fn extract_class_attributes(content: &str, candidates: &mut Vec<CandidateInput>) {
    for (pattern, quote) in [("class=\"", b'"'), ("class='", b'\'')] {
        let mut cursor = 0;
        while let Some(relative) = content[cursor..].find(pattern) {
            let start = cursor + relative;
            if start > 0 && attribute_boundary(content.as_bytes()[start - 1]) {
                cursor = start + pattern.len();
                continue;
            }
            let value_start = start + pattern.len();
            let Some(value_len) = content[value_start..].find(quote as char) else {
                break;
            };
            let value_end = value_start + value_len;
            push_token_candidates(content, value_start, value_end, candidates);
            cursor = value_end + 1;
        }
    }
}

fn extract_string_literals(
    content: &str,
    start: usize,
    end: usize,
    candidates: &mut Vec<CandidateInput>,
) {
    let mut cursor = start;
    while cursor < end {
        let quote = content.as_bytes()[cursor];
        if !matches!(quote, b'\'' | b'"' | b'`') {
            cursor += 1;
            continue;
        }
        let value_start = cursor + 1;
        let mut value_end = value_start;
        while value_end < end {
            if content.as_bytes()[value_end] == quote
                && content.as_bytes().get(value_end.wrapping_sub(1)) != Some(&b'\\')
            {
                break;
            }
            value_end += 1;
        }
        if value_end >= end {
            break;
        }
        push_token_candidates(content, value_start, value_end, candidates);
        cursor = value_end + 1;
    }
}

fn class_attribute_value(
    content: &str,
    start: usize,
    pattern: &str,
    quote: char,
) -> Option<(usize, usize)> {
    let value_start = start + pattern.len();
    let value_len = content.get(value_start..)?.find(quote)?;
    Some((value_start, value_start + value_len))
}

fn extract_bound_class_attributes(content: &str, candidates: &mut Vec<CandidateInput>) {
    for (pattern, quote, direct) in [
        (":class=\"", '"', true),
        (":class='", '\'', true),
        ("v-bind:class=\"", '"', false),
        ("v-bind:class='", '\'', false),
    ] {
        let mut cursor = 0;
        while let Some(relative) = content[cursor..].find(pattern) {
            let start = cursor + relative;
            if direct && start > 0 && attribute_boundary(content.as_bytes()[start - 1]) {
                cursor = start + pattern.len();
                continue;
            }
            let Some((value_start, value_end)) =
                class_attribute_value(content, start, pattern, quote)
            else {
                break;
            };
            extract_string_literals(content, value_start, value_end, candidates);
            cursor = value_end + 1;
        }
    }
}

fn extract_class_constants(content: &str, candidates: &mut Vec<CandidateInput>) {
    let mut cursor = 0;
    while let Some(relative) = content[cursor..].find("const ") {
        let const_start = cursor + relative + "const ".len();
        let identifier_end = content[const_start..]
            .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
            .map_or(content.len(), |length| const_start + length);
        let identifier = &content[const_start..identifier_end];
        cursor = identifier_end;
        if !identifier.ends_with("_CLASSES") {
            continue;
        }
        let mut position = identifier_end;
        while position < content.len() && content.as_bytes()[position].is_ascii_whitespace() {
            position += 1;
        }
        if content.as_bytes().get(position) != Some(&b'=') {
            continue;
        }
        position += 1;
        while position < content.len() && content.as_bytes()[position].is_ascii_whitespace() {
            position += 1;
        }
        let Some(&quote) = content.as_bytes().get(position) else {
            continue;
        };
        if !matches!(quote, b'\'' | b'"' | b'`') {
            continue;
        }
        let value_start = position + 1;
        let Some(value_len) = content[value_start..].find(quote as char) else {
            continue;
        };
        let value_end = value_start + value_len;
        push_token_candidates(content, value_start, value_end, candidates);
        cursor = value_end + 1;
    }
}

/// Static extraction surfaces understood by the TikTools adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticExtractionMode {
    /// HTML-like templates: class attributes/bindings plus `_CLASSES` constants.
    ClassAttributesAndConstants,
    /// TypeScript/JavaScript modules: `_CLASSES` constants only.
    ConstantsOnly,
}

/// Extracts only statically declared utility candidates supported by TikTools.
///
/// Generic full-text scanning sees ordinary TypeScript (`foo?.bar`, SVG path
/// data, object keys) as Tailwind-like variant syntax and correctly reports it
/// as invalid input. The host-side extractor therefore narrows scanning to Vue
/// or HTML `class` attributes, static string literals in Vue class bindings,
/// plus `_CLASSES` string constants, the convention used by the sandboxed plugin
/// UI. This keeps the compiler adapter thin instead of teaching Rust compiler
/// semantics to TypeScript.
pub fn extract_static_candidates(content: &str, mode: StaticExtractionMode) -> Vec<CandidateInput> {
    let mut candidates = Vec::new();
    if mode == StaticExtractionMode::ClassAttributesAndConstants {
        extract_class_attributes(content, &mut candidates);
        extract_bound_class_attributes(content, &mut candidates);
    }
    extract_class_constants(content, &mut candidates);
    candidates
}

/// Compiles all discovered source files into one deterministic utility stylesheet.
///
/// Diagnostics at `error` severity make the build fail because they mean an
/// explicit candidate could not be lowered safely. Warnings remain available
/// to the caller for reporting.
pub fn compile_inputs(inputs: &[PathBuf]) -> Result<UtilityBuild, UtilityCssError> {
    let files = discover_sources(inputs)?;
    let mut compiler = Compiler::new(CompilerConfig::new());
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
        let candidates = extract_static_candidates(input.content(), extraction_mode);
        compiler
            .update_source_with_candidates(input, candidates)
            .map_err(|compile| error(format!("{}: {compile}", file.display())))?;
    }
    let output = compiler.build();
    let mut errors = Vec::new();
    let mut diagnostics = Vec::new();
    for diagnostic in output.diagnostics().iter() {
        let location = match (diagnostic.source(), diagnostic.span()) {
            (Some(source), Some(span)) => {
                format!("{}:{}-{}", source.as_str(), span.start(), span.end())
            }
            (Some(source), None) => source.as_str().to_owned(),
            (None, Some(span)) => format!("{}-{}", span.start(), span.end()),
            (None, None) => String::new(),
        };
        let text = format!(
            "{}{}: {} [{}]",
            if location.is_empty() {
                String::new()
            } else {
                format!("{location}: ")
            },
            severity_name(diagnostic.severity()),
            diagnostic.message(),
            diagnostic.code().as_str(),
        );
        if diagnostic.severity() == Severity::Error {
            errors.push(text.clone());
        }
        diagnostics.push(UtilityDiagnostic {
            severity: diagnostic.severity(),
            text,
        });
    }
    if !errors.is_empty() {
        return Err(error(errors.join("\n")));
    }
    let stats = output.stats();
    Ok(UtilityBuild {
        css: output.css().to_owned(),
        diagnostics,
        sources: stats.sources_scanned(),
        candidates: stats.unique_candidates(),
        rules: stats.rules_generated(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_utility_candidates_from_vue_and_typescript_sources() {
        let root =
            std::env::temp_dir().join(format!("tiktools-utilitycss-test-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join("Widget.vue"),
            r#"<div class="flex items-center gap-2 p-4"></div>"#,
        )
        .unwrap();
        fs::write(
            root.join("tour.ts"),
            r#"const TOUR_CLASSES = 'absolute rounded-lg shadow-lg'; const value = data?.items[0];"#,
        )
        .unwrap();

        let build = compile_inputs(std::slice::from_ref(&root)).unwrap();

        assert!(build.css.contains(".flex{display:flex;}"));
        assert!(build.css.contains(".p-4{padding:1rem;}"));
        assert!(build.css.contains(".rounded-lg{border-radius:0.5rem;}"));
        assert_eq!(build.sources, 2);
        assert!(build.diagnostics.is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn static_extraction_ignores_typescript_control_flow() {
        let candidates = extract_static_candidates(
            "const value = data?.items[0]; const LABEL_CLASSES = 'flex p-2';",
            StaticExtractionMode::ConstantsOnly,
        );

        let raws = candidates
            .iter()
            .map(CandidateInput::raw)
            .collect::<Vec<_>>();
        assert_eq!(raws, ["flex", "p-2"]);
    }

    #[test]
    fn vue_binding_object_keys_are_static_candidates() {
        let candidates = extract_static_candidates(
            r#"<div :class="{ 'text-red-500 flex': active, 'p-2': selected }"></div>"#,
            StaticExtractionMode::ClassAttributesAndConstants,
        );

        let raws = candidates
            .iter()
            .map(CandidateInput::raw)
            .collect::<Vec<_>>();
        assert_eq!(raws, ["text-red-500", "flex", "p-2"]);
    }
}
