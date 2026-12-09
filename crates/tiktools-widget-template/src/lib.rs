//! Restricted widget templates: Vue SFC in, compiled JS + utility CSS out.
//!
//! A widget document is a `.vue` source plus a behavior config. Validation
//! is deliberately small and deterministic so the same crate can guard the
//! editor locally today and the cloud backup endpoint later:
//!
//! - plain templates stay declarative: no script blocks, no event
//!   handlers, `v-html`, `v-model` or bare `v-bind` objects, and
//!   expressions may only read the props of the chosen behavior (plus
//!   `v-for` aliases) — see `expr` for the grammar;
//! - a document may opt into code by adding a `<script setup lang="ts">`
//!   block. Scripted templates additionally allow calls and event
//!   handlers whose roots are behavior props or names the script
//!   defines, and imports of the allowlisted packages (`vue`,
//!   `animejs`) only. Detection is [`template_has_script`]; scripted
//!   documents back up to the owner's private cloud library and pin
//!   into packages (labeled `hasScript`, reviewed by the applying
//!   client), never publish to the public catalog, and are never a
//!   sandbox boundary — the compiled module runs in the OBS page
//!   under the gateway CSP with no credential present;
//! - compilation goes through the embedded vize compiler (which lowers
//!   TypeScript), styles through the utilitycss compiler with a fixed
//!   scope. Nothing user-supplied executes here.

#![forbid(unsafe_code)]

mod animations;
mod expr;

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use tiktools_utilitycss::StaticExtractionMode;
use utilitycss_compiler::{Compiler, CompilerConfig, SourceInput};
use utilitycss_span::SourceId;
use vize_atelier_sfc::{compile_sfc_for_embedding, parse_sfc, SfcCompileOptions, SfcParseOptions};

pub const MAX_TEMPLATE_BYTES: usize = 32 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct WidgetDiagnostic {
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<usize>,
}

impl WidgetDiagnostic {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            line: None,
            column: None,
        }
    }

    fn with_loc(mut self, line: Option<usize>, column: Option<usize>) -> Self {
        self.line = line;
        self.column = column;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompiledWidget {
    /// ES module with a default component export; imports bare `vue`.
    pub js: String,
    /// Utility stylesheet scoped to the widget root, plus any style blocks.
    pub css: String,
}

/// Props a behavior exposes to templates. The runtime feeds exactly these
/// names, so a template referencing anything else can never render.
pub fn props_for_behavior(behavior: &serde_json::Value) -> Vec<&'static str> {
    match behavior.get("type").and_then(|value| value.as_str()) {
        Some("alert") => vec!["name", "username", "avatarUrl"],
        Some("gift-combo") => vec![
            "name",
            "username",
            "avatarUrl",
            "gift",
            "count",
            "diamonds",
            "giftIconUrl",
            "streaking",
        ],
        Some("chat-list") => vec![
            "name",
            "username",
            "avatarUrl",
            "message",
            "emoteOnly",
            "emotes",
        ],
        Some("leaderboard") => vec!["rows", "degraded"],
        Some("ranking") => vec!["rows", "total", "paused"],
        Some("reveal") => vec!["winner"],
        _ => vec![],
    }
}

/// Validates and compiles one template. `scope` is the CSS scope selector the
/// utility rules are rooted under (for example `[data-widget-doc="doc-1"]`).
pub fn compile_template(
    source: &str,
    behavior: &serde_json::Value,
    scope: &str,
) -> Result<CompiledWidget, Vec<WidgetDiagnostic>> {
    if source.len() > MAX_TEMPLATE_BYTES {
        return Err(vec![WidgetDiagnostic::new(format!(
            "template exceeds the {MAX_TEMPLATE_BYTES} byte limit"
        ))]);
    }
    let options = SfcParseOptions {
        filename: "App.vue".into(),
        ..SfcParseOptions::default()
    };
    let descriptor = match parse_sfc(source, options) {
        Ok(descriptor) => descriptor,
        Err(error) => return Err(vec![WidgetDiagnostic::new(error.message)]),
    };

    let mut problems: Vec<WidgetDiagnostic> = Vec::new();
    let Some(template) = descriptor.template.as_ref() else {
        return Err(vec![WidgetDiagnostic::new(
            "template must contain a <template> block",
        )]);
    };
    if template.lang.is_some() {
        problems.push(WidgetDiagnostic::new(
            "non-HTML template languages are not supported",
        ));
    }
    if template.src.is_some() {
        problems.push(WidgetDiagnostic::new(
            "external template references are not allowed",
        ));
    }
    // A non-empty <script setup> opts the document into scripted mode;
    // plain <script> and external references stay rejected.
    let mut scripted = false;
    let mut script_sources: Vec<String> = Vec::new();
    if let Some(script) = &descriptor.script_setup {
        if script.src.is_some() {
            problems.push(WidgetDiagnostic::new(
                "external script references are not allowed",
            ));
        } else if !script.content.trim().is_empty() {
            scripted = true;
            match script.lang.as_deref() {
                None | Some("js") | Some("ts") => {}
                Some(lang) => problems.push(WidgetDiagnostic::new(format!(
                    "script lang `{lang}` is not supported; use ts or js"
                ))),
            }
            script_sources.push(script.content.to_string());
        }
    }
    if let Some(script) = &descriptor.script {
        if script.src.is_some() || !script.content.trim().is_empty() {
            problems.push(WidgetDiagnostic::new(
                "plain <script> blocks are not supported; use <script setup>",
            ));
        }
    }
    if scripted {
        validate_script_imports(&script_sources, &mut problems);
    }
    if !descriptor.custom_blocks.is_empty() {
        problems.push(WidgetDiagnostic::new("custom SFC blocks are not allowed"));
    }
    for style in &descriptor.styles {
        if style.src.is_some() {
            problems.push(WidgetDiagnostic::new(
                "external style references are not allowed",
            ));
        }
        for forbidden in ["@import", "@reference", "@apply", "url(", "expression("] {
            if style.content.contains(forbidden) {
                problems.push(WidgetDiagnostic::new(format!(
                    "style blocks may not contain `{forbidden}`"
                )));
            }
        }
    }

    // Compile first: for scripted templates the compiler's binding
    // metadata names everything the setup script defines, which the
    // template scan then accepts alongside the behavior props.
    let compiled = compile_sfc_for_embedding(&descriptor, SfcCompileOptions::default());
    let mut allowed: HashSet<String> = props_for_behavior(behavior)
        .iter()
        .map(|prop| prop.to_string())
        .collect();
    let result = match compiled {
        Ok(result) => {
            if scripted {
                if let Some(bindings) = &result.bindings {
                    allowed.extend(bindings.bindings.keys().map(ToString::to_string));
                    allowed.extend(bindings.props_aliases.keys().map(ToString::to_string));
                }
            }
            Some(result)
        }
        Err(error) => {
            problems.push(WidgetDiagnostic::new(format!("{error:?}")));
            None
        }
    };
    if let Some(result) = &result {
        for error in &result.errors {
            problems.push(WidgetDiagnostic::new(error.message.to_string()).with_loc(
                error.loc.as_ref().map(|loc| loc.start_line),
                error.loc.as_ref().map(|loc| loc.start_column),
            ));
        }
    }
    scan_template(&template.content, &allowed, scripted, &mut problems);

    if !problems.is_empty() {
        return Err(problems);
    }

    let result = match result {
        Some(result) => result,
        None => {
            return Err(vec![WidgetDiagnostic::new(
                "template did not produce a component",
            )]);
        }
    };
    if !result.exports_component {
        return Err(vec![WidgetDiagnostic::new(
            "template did not produce a component",
        )]);
    }
    let js = result.code.to_string();
    if js.contains("from \"./") || js.contains("from '../") || js.contains("from \"../") {
        return Err(vec![WidgetDiagnostic::new(
            "relative imports are not allowed",
        )]);
    }

    let css = compile_css(source, result.css.as_deref(), scope)?;
    Ok(CompiledWidget { js, css })
}

/// Built-in animation utilities the utilitycss compiler already emits
/// (with their `@keyframes`); never partitioned into our preset rules.
const BUILTIN_ANIMATIONS: &[&str] = &[
    "animate-none",
    "animate-spin",
    "animate-ping",
    "animate-pulse",
    "animate-bounce",
];

fn lookup(table: &'static [(&'static str, &'static str)], token: &str) -> Option<&'static str> {
    table
        .iter()
        .find(|(name, _)| *name == token)
        .map(|(_, value)| *value)
}

fn numeric_ms(token: &str) -> Option<String> {
    if !token.is_empty() && token.bytes().all(|byte| byte.is_ascii_digit()) {
        Some(format!("{token}ms"))
    } else {
        None
    }
}

fn contains_word(haystack: &str, needle: &str) -> bool {
    haystack.match_indices(needle).any(|(index, _)| {
        let before = haystack[..index].chars().next_back();
        let after = haystack[index + needle.len()..].chars().next();
        !matches!(before, Some(ch) if ch.is_ascii_alphanumeric() || ch == '-')
            && !matches!(after, Some(ch) if ch.is_ascii_alphanumeric() || ch == '-')
    })
}

/// Splits animation candidates the utility compiler does not know (the
/// replicated preset catalog and its modifiers) from the rest, emitting
/// scoped rules plus only the `@keyframes` actually used.
fn partition_animation_candidates(
    candidates: Vec<utilitycss_compiler::CandidateInput>,
    scope: &str,
) -> Result<(Vec<utilitycss_compiler::CandidateInput>, String), Vec<WidgetDiagnostic>> {
    use std::collections::BTreeSet;
    let mut rest = Vec::new();
    let mut rules: Vec<String> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut used_keyframes: BTreeSet<&'static str> = BTreeSet::new();
    let mut problems = Vec::new();
    for candidate in candidates {
        let raw = candidate.raw().to_owned();
        if raw.contains(':') || BUILTIN_ANIMATIONS.contains(&raw.as_str()) {
            rest.push(candidate);
            continue;
        }
        let mut emit = |property: &str, value: &str, rules: &mut Vec<String>| {
            if seen.insert(raw.clone()) {
                rules.push(format!("{scope} .{raw} {{ {property}: {value}; }}"));
            }
        };
        if let Some(preset_name) = raw.strip_prefix("animate-") {
            if let Some(preset) = animations::ANIMATION_PRESETS
                .iter()
                .find(|preset| preset.name == preset_name)
            {
                emit("animation", preset.shorthand, &mut rules);
                used_keyframes.insert(preset.name);
                continue;
            }
        }
        if let Some(token) = raw.strip_prefix("animate-delay-") {
            match numeric_ms(token)
                .or_else(|| lookup(animations::ANIMATION_DELAYS, token).map(str::to_owned))
            {
                Some(value) => emit("animation-delay", &value, &mut rules),
                None => problems.push(WidgetDiagnostic::new(format!(
                    "unknown animation delay `{token}`"
                ))),
            }
            continue;
        }
        if let Some(token) = raw.strip_prefix("animate-duration-") {
            match numeric_ms(token)
                .or_else(|| lookup(animations::ANIMATION_DURATIONS, token).map(str::to_owned))
            {
                Some(value) => emit("animation-duration", &value, &mut rules),
                None => problems.push(WidgetDiagnostic::new(format!(
                    "unknown animation duration `{token}`"
                ))),
            }
            continue;
        }
        if let Some(token) = raw.strip_prefix("animate-fill-mode-") {
            match lookup(animations::ANIMATION_FILL_MODES, token) {
                Some(value) => emit("animation-fill-mode", value, &mut rules),
                None => problems.push(WidgetDiagnostic::new(format!(
                    "unknown animation fill mode `{token}`"
                ))),
            }
            continue;
        }
        if let Some(token) = raw.strip_prefix("animate-iteration-count-") {
            let numeric = (!token.is_empty() && token.bytes().all(|byte| byte.is_ascii_digit()))
                .then(|| token.to_owned());
            match numeric.or_else(|| {
                lookup(animations::ANIMATION_ITERATION_COUNTS, token).map(str::to_owned)
            }) {
                Some(value) => emit("animation-iteration-count", &value, &mut rules),
                None => problems.push(WidgetDiagnostic::new(format!(
                    "unknown animation iteration count `{token}`"
                ))),
            }
            continue;
        }
        if let Some(token) = raw.strip_prefix("animate-steps-") {
            let numeric = (!token.is_empty() && token.bytes().all(|byte| byte.is_ascii_digit()))
                .then(|| token.to_owned());
            match numeric.or_else(|| lookup(animations::ANIMATION_STEPS, token).map(str::to_owned))
            {
                Some(value) => emit(
                    "animation-timing-function",
                    &format!("steps({value})"),
                    &mut rules,
                ),
                None => problems.push(WidgetDiagnostic::new(format!(
                    "unknown animation steps `{token}`"
                ))),
            }
            continue;
        }
        if let Some(token) = raw.strip_prefix("animate-bezier-") {
            match lookup(animations::ANIMATION_BEZIERS, token) {
                Some(value) => emit("animation-timing-function", value, &mut rules),
                None => problems.push(WidgetDiagnostic::new(format!(
                    "unknown animation bezier `{token}`"
                ))),
            }
            continue;
        }
        if let Some(token) = raw.strip_prefix("animate-direction-") {
            if ["normal", "reverse", "alternate", "alternate-reverse"].contains(&token) {
                emit("animation-direction", token, &mut rules);
                continue;
            }
            problems.push(WidgetDiagnostic::new(format!(
                "unknown animation direction `{token}`"
            )));
            continue;
        }
        match raw.as_str() {
            "animate-ease" => emit("animation-timing-function", "ease", &mut rules),
            "animate-ease-in" => emit("animation-timing-function", "ease-in", &mut rules),
            "animate-ease-out" => emit("animation-timing-function", "ease-out", &mut rules),
            "animate-ease-in-out" => emit("animation-timing-function", "ease-in-out", &mut rules),
            "animate-linear" => emit("animation-timing-function", "linear", &mut rules),
            _ => rest.push(candidate),
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let mut css = rules.join("\n");
    Ok((rest, std::mem::take(&mut css)))
}

fn compile_css(
    source: &str,
    style_blocks: Option<&str>,
    scope: &str,
) -> Result<String, Vec<WidgetDiagnostic>> {
    let candidates = tiktools_utilitycss::extract_static_candidates(
        source,
        StaticExtractionMode::ClassAttributesAndConstants,
    );
    let (candidates, animation_rules) = partition_animation_candidates(candidates, scope)?;
    let config = CompilerConfig::new().with_scope(scope.to_owned());
    let mut compiler = Compiler::new(config);
    let input = SourceInput::new(SourceId::new("App.vue".to_owned()), source.to_owned())
        .with_path("App.vue");
    if let Err(error) = compiler.update_source_with_candidates(input, candidates) {
        return Err(vec![WidgetDiagnostic::new(format!(
            "utility compilation failed: {error}"
        ))]);
    }
    let output = compiler.build();
    let mut problems = Vec::new();
    let mut css = output.css().to_owned();
    for diagnostic in output.diagnostics().iter() {
        if format!("{:?}", diagnostic.severity()).contains("Error") {
            problems.push(WidgetDiagnostic::new(format!(
                "utility compilation failed: {diagnostic:?}"
            )));
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    if !animation_rules.is_empty() {
        if !css.is_empty() {
            css.push('\n');
        }
        css.push_str(&animation_rules);
    }
    // Keyframes for emitted preset rules plus any catalogued animation an
    // arbitrary `animate-[...]` value references.
    let mut emitted: Vec<&str> = Vec::new();
    for preset in animations::ANIMATION_PRESETS {
        if (animation_rules.contains(&format!(".animate-{}", preset.name))
            || contains_word(&css, preset.name))
            && !emitted.contains(&preset.name)
        {
            css.push('\n');
            css.push_str(&format!(
                "@keyframes {} {{{}}}",
                preset.name, preset.keyframes
            ));
            emitted.push(preset.name);
        }
    }
    if let Some(blocks) = style_blocks {
        if !blocks.trim().is_empty() {
            css.push('\n');
            css.push_str(blocks.trim_end());
        }
    }
    Ok(css)
}

/// Scans one template block for forbidden constructs and validates every
/// expression against the allowed prop roots (plus `v-for` aliases).
fn scan_template(
    content: &str,
    allowed: &HashSet<String>,
    scripted: bool,
    problems: &mut Vec<WidgetDiagnostic>,
) {
    let allowed = &mut allowed.clone();
    let bytes = content.as_bytes();
    let mut cursor = 0;
    while cursor < bytes.len() {
        if content[cursor..].starts_with("<!--") {
            match content[cursor..].find("-->") {
                Some(end) => cursor += end + 3,
                None => break,
            }
            continue;
        }
        if content[cursor..].starts_with("{{") {
            match content[cursor + 2..].find("}}") {
                Some(end) => {
                    let expression = &content[cursor + 2..cursor + 2 + end];
                    check_expression(expression, allowed, scripted, problems);
                    cursor += 2 + end + 2;
                }
                None => {
                    problems.push(WidgetDiagnostic::new("unclosed {{ }} interpolation"));
                    break;
                }
            }
            continue;
        }
        if bytes[cursor] == b'<'
            && cursor + 1 < bytes.len()
            && (bytes[cursor + 1].is_ascii_alphabetic() || bytes[cursor + 1] == b'/')
        {
            cursor = scan_tag(content, cursor, allowed, scripted, problems);
            continue;
        }
        cursor += content[cursor..].chars().next().map_or(1, char::len_utf8);
    }
}

fn check_expression(
    expression: &str,
    allowed: &HashSet<String>,
    scripted: bool,
    problems: &mut Vec<WidgetDiagnostic>,
) {
    let result = expr::validate_expression_calls(expression.trim(), allowed, scripted);
    if let Err(message) = result {
        problems.push(WidgetDiagnostic::new(format!(
            "invalid expression `{}`: {message}",
            expression.trim()
        )));
    }
}

fn scan_tag(
    content: &str,
    start: usize,
    allowed: &mut HashSet<String>,
    scripted: bool,
    problems: &mut Vec<WidgetDiagnostic>,
) -> usize {
    let bytes = content.as_bytes();
    let mut cursor = start + 1;
    if bytes.get(cursor) == Some(&b'/') {
        cursor += 1;
    }
    while cursor < bytes.len()
        && (bytes[cursor].is_ascii_alphanumeric() || matches!(bytes[cursor], b'-' | b'_' | b':'))
    {
        cursor += 1;
    }
    let mut attrs: Vec<(String, Option<String>)> = Vec::new();
    while cursor < bytes.len() {
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        match bytes.get(cursor) {
            Some(b'>') => {
                check_attrs(&attrs, allowed, scripted, problems);
                return cursor + 1;
            }
            Some(b'/') if bytes.get(cursor + 1) == Some(&b'>') => {
                check_attrs(&attrs, allowed, scripted, problems);
                return cursor + 2;
            }
            None => return cursor,
            _ => {}
        }
        let name_start = cursor;
        while cursor < bytes.len()
            && !bytes[cursor].is_ascii_whitespace()
            && !matches!(bytes[cursor], b'=' | b'>' | b'/')
        {
            cursor += 1;
        }
        let name = content[name_start..cursor].to_owned();
        let mut value = None;
        let mut lookahead = cursor;
        while lookahead < bytes.len() && bytes[lookahead].is_ascii_whitespace() {
            lookahead += 1;
        }
        if bytes.get(lookahead) == Some(&b'=') {
            lookahead += 1;
            while lookahead < bytes.len() && bytes[lookahead].is_ascii_whitespace() {
                lookahead += 1;
            }
            if matches!(bytes.get(lookahead), Some(b'"' | b'\'')) {
                let quote = bytes[lookahead];
                let value_start = lookahead + 1;
                let mut value_end = value_start;
                while value_end < bytes.len() && bytes[value_end] != quote {
                    value_end += 1;
                }
                value = Some(content[value_start..value_end].to_owned());
                cursor = (value_end + 1).min(bytes.len());
            } else {
                cursor = lookahead;
            }
        }
        if !name.is_empty() {
            attrs.push((name, value));
        }
    }
    check_attrs(&attrs, allowed, scripted, problems);
    cursor
}

fn check_attrs(
    attrs: &[(String, Option<String>)],
    allowed: &mut HashSet<String>,
    scripted: bool,
    problems: &mut Vec<WidgetDiagnostic>,
) {
    // v-for first: its aliases are in scope for the element's other bindings.
    for (name, value) in attrs {
        if name == "v-for" {
            if let Some(value) = value {
                match expr::parse_v_for(value) {
                    Ok((aliases, source_expr)) => {
                        check_expression(&source_expr, allowed, scripted, problems);
                        allowed.extend(aliases);
                    }
                    Err(message) => problems.push(WidgetDiagnostic::new(message)),
                }
            }
        }
    }
    for (name, value) in attrs {
        let lower = name.to_ascii_lowercase();
        if lower.starts_with('@') || lower.starts_with("v-on") {
            if scripted {
                if let Some(value) = value {
                    if let Err(message) = expr::validate_handler(value.trim(), allowed) {
                        problems.push(WidgetDiagnostic::new(format!(
                            "invalid handler `{name}`: {message}"
                        )));
                    }
                }
            } else {
                problems.push(WidgetDiagnostic::new(format!(
                    "event handlers (`{name}`) are not allowed"
                )));
            }
            continue;
        }
        if lower == "v-html" {
            problems.push(WidgetDiagnostic::new("v-html is not allowed"));
            continue;
        }
        if lower == "v-model" || lower.starts_with("v-model.") || lower.starts_with("v-model:") {
            problems.push(WidgetDiagnostic::new("v-model is not allowed"));
            continue;
        }
        if lower == "v-bind" {
            problems.push(WidgetDiagnostic::new("bare v-bind objects are not allowed"));
            continue;
        }
        if lower.len() > 2 && lower.starts_with("on") && value.is_some() {
            problems.push(WidgetDiagnostic::new(format!(
                "inline handler attribute `{name}` is not allowed"
            )));
            continue;
        }
        let Some(value) = value else { continue };
        let bound = lower.starts_with(':') || lower.starts_with("v-bind:");
        let directive = matches!(lower.as_str(), "v-if" | "v-else-if" | "v-show" | "v-text");
        if bound || directive {
            check_expression(value, allowed, scripted, problems);
        } else if matches!(lower.as_str(), "src" | "href") {
            let trimmed = value.trim();
            if trimmed.starts_with("javascript:") || trimmed.starts_with("data:text/html") {
                problems.push(WidgetDiagnostic::new(format!(
                    "unsafe URL in `{name}` attribute"
                )));
            }
        } else if lower == "style" && (value.contains("url(") || value.contains("expression(")) {
            problems.push(WidgetDiagnostic::new(
                "style attributes may not contain url() or expression()",
            ));
        }
    }
}

/// Packages a `<script setup>` block may import. The bundle emits
/// exactly these assets and maps them in the page importmap; anything
/// else would fail to resolve in the OBS page.
/// Bare specifiers scripted templates may import, mapped to the asset
/// files the widget bundle emits for them. Resolution goes through
/// oxc_resolver against a per-process placeholder asset tree (the
/// resolver checks the real filesystem), so the allowlist is a
/// resolution map — the shape per-document libraries will plug into
/// later — not a string comparison.
const SCRIPT_ASSETS: &[(&str, &str)] = &[("vue", "vue.js"), ("animejs", "animejs.js")];

#[derive(Debug, Clone, PartialEq)]
enum ScriptToken {
    Ident(String),
    Text(String),
    Punct(char),
}

/// Minimal script lexer for the import policy: strings and comments
/// never yield tokens the policy could mistake for imports, and
/// template literals are consumed whole. This guards accidental
/// resolution failures in scripted (already trusted) documents; it is
/// deliberately not a sandbox.
fn lex_script(source: &str) -> Vec<ScriptToken> {
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut cursor = 0;
    while cursor < bytes.len() {
        let byte = bytes[cursor];
        match byte {
            b' ' | b'\t' | b'\n' | b'\r' => cursor += 1,
            b'/' if bytes.get(cursor + 1) == Some(&b'/') => {
                while cursor < bytes.len() && bytes[cursor] != b'\n' {
                    cursor += 1;
                }
            }
            b'/' if bytes.get(cursor + 1) == Some(&b'*') => {
                cursor += 2;
                while cursor + 1 < bytes.len()
                    && !(bytes[cursor] == b'*' && bytes[cursor + 1] == b'/')
                {
                    cursor += 1;
                }
                cursor = (cursor + 2).min(bytes.len());
            }
            b'\'' | b'"' => {
                let quote = byte;
                cursor += 1;
                let start = cursor;
                while cursor < bytes.len() {
                    match bytes[cursor] {
                        b'\\' => cursor += 2,
                        value if value == quote => break,
                        _ => cursor += 1,
                    }
                }
                let end = cursor.min(bytes.len());
                tokens.push(ScriptToken::Text(source[start..end].to_owned()));
                cursor = (cursor + 1).min(bytes.len());
            }
            b'`' => {
                cursor += 1;
                while cursor < bytes.len() {
                    match bytes[cursor] {
                        b'\\' => cursor += 2,
                        b'`' => break,
                        _ => cursor += 1,
                    }
                }
                tokens.push(ScriptToken::Text(String::new()));
                cursor = (cursor + 1).min(bytes.len());
            }
            value if value.is_ascii_alphabetic() || value == b'_' || value == b'$' => {
                let start = cursor;
                while cursor < bytes.len()
                    && (bytes[cursor].is_ascii_alphanumeric()
                        || bytes[cursor] == b'_'
                        || bytes[cursor] == b'$')
                {
                    cursor += 1;
                }
                tokens.push(ScriptToken::Ident(source[start..cursor].to_owned()));
            }
            value if value.is_ascii_digit() => {
                while cursor < bytes.len()
                    && (bytes[cursor].is_ascii_alphanumeric()
                        || bytes[cursor] == b'.'
                        || bytes[cursor] == b'_')
                {
                    cursor += 1;
                }
            }
            _ => {
                let ch = source[cursor..].chars().next().unwrap_or('?');
                tokens.push(ScriptToken::Punct(ch));
                cursor += ch.len_utf8();
            }
        }
    }
    tokens
}

fn script_import_resolves(specifier: &str) -> bool {
    use std::path::PathBuf;
    use std::sync::OnceLock;
    static RESOLVER: OnceLock<(PathBuf, oxc_resolver::Resolver)> = OnceLock::new();
    let (root, resolver) = RESOLVER.get_or_init(|| {
        let root = std::env::temp_dir().join("tiktools-widget-template-assets");
        let _ = std::fs::create_dir_all(&root);
        for (_, file) in SCRIPT_ASSETS {
            let _ = std::fs::write(root.join(file), "");
        }
        let alias = SCRIPT_ASSETS
            .iter()
            .map(|(name, file)| {
                (
                    format!("{name}$"),
                    vec![oxc_resolver::AliasValue::Path(
                        root.join(file).to_string_lossy().into_owned(),
                    )],
                )
            })
            .collect();
        let resolver = oxc_resolver::Resolver::new(oxc_resolver::ResolveOptions {
            alias,
            ..Default::default()
        });
        (root, resolver)
    });
    resolver.resolve(root, specifier).is_ok()
}

fn check_import_specifier(specifier: &str, problems: &mut Vec<WidgetDiagnostic>) {
    if !script_import_resolves(specifier) {
        let allowed = SCRIPT_ASSETS
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
            .join(", ");
        problems.push(WidgetDiagnostic::new(format!(
            "import of `{specifier}` is not allowed; allowed packages: {allowed}"
        )));
    }
}

fn validate_script_imports(sources: &[String], problems: &mut Vec<WidgetDiagnostic>) {
    for source in sources {
        let tokens = lex_script(source);
        for (index, token) in tokens.iter().enumerate() {
            let ScriptToken::Ident(word) = token else {
                continue;
            };
            match word.as_str() {
                "import" => match tokens.get(index + 1) {
                    Some(ScriptToken::Punct('(')) => {
                        problems.push(WidgetDiagnostic::new(
                            "dynamic import() is not allowed in widget scripts",
                        ));
                    }
                    Some(ScriptToken::Text(specifier)) => {
                        check_import_specifier(specifier, problems);
                    }
                    _ => {}
                },
                "require" if matches!(tokens.get(index + 1), Some(ScriptToken::Punct('('))) => {
                    problems.push(WidgetDiagnostic::new(
                        "require() is not allowed in widget scripts",
                    ));
                }
                "from" => {
                    if let Some(ScriptToken::Text(specifier)) = tokens.get(index + 1) {
                        check_import_specifier(specifier, problems);
                    }
                }
                _ => {}
            }
        }
    }
}

/// True when the source carries a script block with content (or an
/// external script reference): the document opted into scripted mode.
/// Backup and package paths label such documents `hasScript`; the
/// compiler still refuses plain `<script>`, external references,
/// dynamic imports and non-allowlisted specifiers.
pub fn template_has_script(source: &str) -> bool {
    let options = SfcParseOptions {
        filename: "App.vue".into(),
        ..SfcParseOptions::default()
    };
    let Ok(descriptor) = parse_sfc(source, options) else {
        return false;
    };
    descriptor
        .script_setup
        .iter()
        .chain(descriptor.script.iter())
        .any(|script| script.src.is_some() || !script.content.trim().is_empty())
}

/// Built-in starter templates, one per behavior family the editor offers.
pub fn default_template(kind: &str) -> Option<&'static str> {
    let source = match kind {
        "follow" => include_str!("../templates/follow.vue"),
        "gift" => include_str!("../templates/gift.vue"),
        "chat" => include_str!("../templates/chat.vue"),
        "share" => include_str!("../templates/share.vue"),
        "subscribe" => include_str!("../templates/subscribe.vue"),
        "likes" => include_str!("../templates/likes.vue"),
        "ranking" => include_str!("../templates/ranking.vue"),
        "reveal" => include_str!("../templates/reveal.vue"),
        _ => return None,
    };
    Some(source)
}

/// Default behavior config for a starter kind.
pub fn default_behavior(kind: &str, ranking_id: &str) -> Option<serde_json::Value> {
    let value = match kind {
        "follow" => serde_json::json!({"type": "alert", "event": "follow", "visibleMs": 4000}),
        "share" => serde_json::json!({"type": "alert", "event": "share", "visibleMs": 4000}),
        "subscribe" => {
            serde_json::json!({"type": "alert", "event": "subscribe", "visibleMs": 5000})
        }
        "gift" => {
            serde_json::json!({"type": "gift-combo", "visibleMs": 4000, "comboTimeoutMs": 8000, "minDiamonds": 1})
        }
        "chat" => serde_json::json!({"type": "chat-list", "limit": 6}),
        "likes" => serde_json::json!({"type": "leaderboard", "limit": 5}),
        "ranking" => serde_json::json!({"type": "ranking", "rankingId": ranking_id}),
        "reveal" => serde_json::json!({"type": "reveal", "rankingId": ranking_id}),
        _ => return None,
    };
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn gift_behavior() -> serde_json::Value {
        json!({"type": "gift-combo", "visibleMs": 4000, "comboTimeoutMs": 8000, "minDiamonds": 1})
    }

    #[test]
    fn compiles_a_plain_template_with_utility_classes() {
        let source = r#"<template><div class="flex gap-2"><span>{{ name }}</span><span>x{{ count }}</span></div></template>"#;
        let compiled =
            compile_template(source, &gift_behavior(), "[data-widget-doc=\"doc-1\"]").unwrap();
        assert!(compiled.js.contains("name"), "{}", compiled.js);
        assert!(compiled.css.contains(".flex"), "{}", compiled.css);
    }

    #[test]
    fn plain_templates_reject_handlers_calls_and_unknown_names() {
        let behavior = gift_behavior();
        for source in [
            "<template><p v-html=\"name\"></p></template>",
            "<template><button @click=\"name\">x</button></template>",
            "<template><p>{{ name.toUpperCase() }}</p></template>",
            "<template><p>{{ secret }}</p></template>",
            "<script>const x = 1</script><template><p>x</p></template>",
        ] {
            let errors =
                compile_template(source, &behavior, "[data-widget-doc=\"doc-1\"]").unwrap_err();
            assert!(!errors.is_empty(), "expected rejection for {source}");
        }
    }

    #[test]
    fn script_setup_ts_compiles_with_calls_handlers_and_allowed_imports() {
        let source = r#"<script setup lang="ts">
import { ref } from "vue";
import { animate } from "animejs";
const count = ref(0);
const proxy: { v: number } = { v: 1 };
void animate(proxy, { v: 2, duration: 100 });
function fmt(value: string): string {
    return value.toUpperCase();
}
function inc(): void {
    count.value += 1;
}
</script><template><div @click="inc()"><p>{{ fmt(name) }} x{{ count }}</p><p>{{ proxy.v }}</p></div></template>"#;
        let compiled =
            compile_template(source, &gift_behavior(), "[data-widget-doc=\"doc-1\"]").unwrap();
        assert!(compiled.js.contains("animejs"), "{}", compiled.js);
        assert!(compiled.js.contains("inc"), "{}", compiled.js);
        // TypeScript is lowered away by the compiler.
        assert!(!compiled.js.contains(": string"), "{}", compiled.js);
        assert!(template_has_script(source));
        assert!(!template_has_script("<template><p>x</p></template>"));
    }

    #[test]
    fn scripted_templates_reject_disallowed_imports_and_unknown_names() {
        let behavior = gift_behavior();
        for source in [
            "<script setup>import fs from \"node:fs\";</script><template><p>x</p></template>",
            "<script setup>import \"./local.js\";</script><template><p>x</p></template>",
            "<script setup>const load = () => import(\"animejs\");</script><template><p>x</p></template>",
            "<script setup lang=\"jsx\">const x = <p/>;</script><template><p>x</p></template>",
            "<script setup>const known = 1;</script><template><p>{{ unknown }}</p></template>",
        ] {
            let errors =
                compile_template(source, &behavior, "[data-widget-doc=\"doc-1\"]").unwrap_err();
            assert!(!errors.is_empty(), "expected rejection for {source}");
        }
    }

    #[test]
    fn allows_v_for_aliases_and_simple_operators() {
        let source = r#"<template><ul><li v-for="row in rows" :key="row.rank">{{ row.label }} {{ row.score > 0 ? row.percent : '0%' }}</li></ul></template>"#;
        let compiled = compile_template(
            source,
            &json!({"type": "ranking", "rankingId": "r1"}),
            "[data-widget-doc=\"doc-1\"]",
        );
        assert!(compiled.is_ok(), "{compiled:?}");
    }

    #[test]
    fn emits_preset_animation_rules_and_keyframes() {
        let source = r#"<template><div class="animate-fade-in-up animate-delay-200 animate-duration-slow animate-fill-mode-both"><p>{{ name }}</p></div></template>"#;
        let compiled = compile_template(
            source,
            &json!({"type": "alert", "event": "follow", "visibleMs": 4000}),
            "[data-widget-doc=\"doc-1\"]",
        )
        .unwrap();
        assert!(
            compiled.css.contains(".animate-fade-in-up"),
            "{}",
            compiled.css
        );
        assert!(
            compiled.css.contains("animation-delay: 200ms"),
            "{}",
            compiled.css
        );
        assert!(
            compiled.css.contains("animation-duration: 400ms"),
            "{}",
            compiled.css
        );
        assert!(
            compiled.css.contains("@keyframes fade-in-up"),
            "{}",
            compiled.css
        );
        assert!(
            !compiled.css.contains("@keyframes pop"),
            "unused keyframes stay out: {}",
            compiled.css
        );
    }

    #[test]
    fn rejects_unknown_animation_tokens() {
        let source = r#"<template><div class="animate-delay-banana"><p>x</p></div></template>"#;
        let errors =
            compile_template(source, &gift_behavior(), "[data-widget-doc=\"doc-1\"]").unwrap_err();
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("unknown animation delay")),
            "{errors:?}"
        );
    }

    #[test]
    fn arbitrary_animation_values_pull_matching_keyframes() {
        let source =
            r#"<template><div class="animate-[pop_1s_ease-out_both]"><p>x</p></div></template>"#;
        let compiled =
            compile_template(source, &gift_behavior(), "[data-widget-doc=\"doc-1\"]").unwrap();
        assert!(compiled.css.contains("@keyframes pop"), "{}", compiled.css);
    }

    #[test]
    fn embedded_compiler_handles_modern_setup_features() {
        // Probe of the embedded vize path: features scripted widgets may
        // reach for. Failures here are upstream vize gaps to report, not
        // to silence — adjust only with a linked issue.
        let behavior = gift_behavior();
        for source in [
            // useTemplateRef + type-only imports + defineSlots typing
            "<script setup lang=\"ts\">import { useTemplateRef } from \"vue\"; import type { Ref } from \"vue\"; const card: Ref<HTMLElement | null> = useTemplateRef(\"card\"); void card;</script><template><div ref=\"card\">{{ name }}</div></template>",
            // top-level await (async setup)
            "<script setup lang=\"ts\">const ready: number = await Promise.resolve(1);</script><template><p>{{ ready }}</p></template>",
            // generic component
            "<script setup lang=\"ts\" generic=\"T extends string\">const props = defineProps<{ items: T[] }>();</script><template><p>{{ props.items[0] }}</p></template>",
            // defineModel
            "<script setup lang=\"ts\">const model = defineModel<string>();</script><template><p>{{ model }}</p></template>",
        ] {
            let compiled = compile_template(source, &behavior, "[data-widget-doc=\"doc-1\"]");
            assert!(compiled.is_ok(), "{source}: {compiled:?}");
        }
    }

    #[test]
    fn every_default_template_compiles() {
        for kind in [
            "follow",
            "gift",
            "chat",
            "share",
            "subscribe",
            "likes",
            "ranking",
            "reveal",
        ] {
            let behavior = default_behavior(kind, "preview").unwrap();
            let compiled = compile_template(
                default_template(kind).unwrap(),
                &behavior,
                "[data-widget-doc=\"doc-1\"]",
            );
            assert!(compiled.is_ok(), "{kind}: {compiled:?}");
        }
    }
}
