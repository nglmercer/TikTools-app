//! Restricted widget templates: Vue SFC in, compiled JS + utility CSS out.
//!
//! A widget document is a template-only `.vue` source plus a behavior config.
//! Validation is deliberately small and deterministic so the same crate can
//! guard the editor locally today and the cloud backup endpoint later:
//!
//! - no script blocks, no imports, no external block references;
//! - no event handlers, `v-html`, `v-model` or bare `v-bind` objects;
//! - expressions may only read the props of the chosen behavior (plus
//!   `v-for` aliases) — see `expr` for the grammar;
//! - compilation goes through the embedded vize compiler, styles through the
//!   utilitycss compiler with a fixed scope. Nothing user-supplied executes
//!   here: the output is a render function module and a stylesheet.

#![forbid(unsafe_code)]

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
    for script in descriptor
        .script
        .iter()
        .chain(descriptor.script_setup.iter())
    {
        if script.src.is_some() || !script.content.trim().is_empty() {
            problems.push(WidgetDiagnostic::new(
                "script blocks are not allowed; templates only receive behavior props",
            ));
        }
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

    let allowed: HashSet<String> = props_for_behavior(behavior)
        .iter()
        .map(|prop| prop.to_string())
        .collect();
    scan_template(&template.content, &allowed, &mut problems);

    if !problems.is_empty() {
        return Err(problems);
    }

    let result = match compile_sfc_for_embedding(&descriptor, SfcCompileOptions::default()) {
        Ok(result) => result,
        Err(error) => return Err(vec![WidgetDiagnostic::new(format!("{error:?}"))]),
    };
    if !result.errors.is_empty() {
        return Err(result
            .errors
            .iter()
            .map(|error| WidgetDiagnostic {
                message: error.message.to_string(),
                line: error.loc.as_ref().map(|loc| loc.start_line),
                column: error.loc.as_ref().map(|loc| loc.start_column),
            })
            .collect());
    }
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

fn compile_css(
    source: &str,
    style_blocks: Option<&str>,
    scope: &str,
) -> Result<String, Vec<WidgetDiagnostic>> {
    let candidates = tiktools_utilitycss::extract_static_candidates(
        source,
        StaticExtractionMode::ClassAttributesAndConstants,
    );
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
fn scan_template(content: &str, allowed: &HashSet<String>, problems: &mut Vec<WidgetDiagnostic>) {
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
                    check_expression(expression, allowed, problems);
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
            cursor = scan_tag(content, cursor, allowed, problems);
            continue;
        }
        cursor += content[cursor..].chars().next().map_or(1, char::len_utf8);
    }
}

fn check_expression(
    expression: &str,
    allowed: &HashSet<String>,
    problems: &mut Vec<WidgetDiagnostic>,
) {
    if let Err(message) = expr::validate_expression(expression.trim(), allowed) {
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
                check_attrs(&attrs, allowed, problems);
                return cursor + 1;
            }
            Some(b'/') if bytes.get(cursor + 1) == Some(&b'>') => {
                check_attrs(&attrs, allowed, problems);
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
    check_attrs(&attrs, allowed, problems);
    cursor
}

fn check_attrs(
    attrs: &[(String, Option<String>)],
    allowed: &mut HashSet<String>,
    problems: &mut Vec<WidgetDiagnostic>,
) {
    // v-for first: its aliases are in scope for the element's other bindings.
    for (name, value) in attrs {
        if name == "v-for" {
            if let Some(value) = value {
                match expr::parse_v_for(value) {
                    Ok((aliases, source_expr)) => {
                        check_expression(&source_expr, allowed, problems);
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
            problems.push(WidgetDiagnostic::new(format!(
                "event handlers (`{name}`) are not allowed"
            )));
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
            check_expression(value, allowed, problems);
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
    fn rejects_scripts_handlers_and_calls() {
        let behavior = gift_behavior();
        for source in [
            "<script setup>const x = alert(1)</script><template><p>x</p></template>",
            "<template><p v-html=\"name\"></p></template>",
            "<template><button @click=\"name\">x</button></template>",
            "<template><p>{{ name.toUpperCase() }}</p></template>",
            "<template><p>{{ secret }}</p></template>",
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
