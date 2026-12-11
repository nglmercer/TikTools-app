//! Stable, lightweight toolchain contract.
//!
//! This crate deliberately carries no Vue or CSS compiler dependency. Hosts can
//! link it cheaply while the heavy implementation runs behind the process
//! boundary in `tiktools-toolchain`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

pub const TOOLCHAIN_PLUGIN_ID: &str = "tiktools.toolchain";
pub const COMPILE_WIDGET_ACTION: &str = "tiktools.toolchain.compileWidget";
pub const COMPILE_PLUGIN_ARTIFACTS_ACTION: &str = "tiktools.toolchain.compilePluginArtifacts";
pub const TOOLCHAIN_BINARY_NAME: &str = "tiktools-toolchain";
pub const MAX_TEMPLATE_BYTES: usize = 32 * 1024;
/// Marker written beside compiled plugin artifacts when the complete
/// styles+SFC artifact set matches this format version. Caches without the
/// marker predate versioned compiler output and are recompiled once on demand.
pub const ARTIFACT_FORMAT_FILE: &str = "artifact.format";
pub const ARTIFACT_FORMAT_VERSION: &str = "1";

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
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            line: None,
            column: None,
        }
    }

    pub fn with_loc(mut self, line: Option<usize>, column: Option<usize>) -> Self {
        self.line = line;
        self.column = column;
        self
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CompiledWidget {
    /// ES module with a default component export; imports bare `vue`.
    pub js: String,
    /// Utility stylesheet scoped to the widget root, plus any style blocks.
    pub css: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CompileWidgetRequest {
    pub source: String,
    pub behavior: serde_json::Value,
    pub scope: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CompilePluginArtifactsRequest {
    pub cache_dir: std::path::PathBuf,
    pub plugin_id: String,
    pub install_dir: std::path::PathBuf,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CompilePluginArtifactsResponse {
    pub styles: bool,
    pub sfcs: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CompileWidgetResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compiled: Option<CompiledWidget>,
    #[serde(default)]
    pub diagnostics: Vec<WidgetDiagnostic>,
}

impl CompileWidgetResponse {
    pub fn compiled(compiled: CompiledWidget) -> Self {
        Self {
            compiled: Some(compiled),
            diagnostics: Vec::new(),
        }
    }

    pub fn diagnostics(diagnostics: Vec<WidgetDiagnostic>) -> Self {
        Self {
            compiled: None,
            diagnostics,
        }
    }
}

/// True when the source carries a script block with content or an external
/// script reference. This is a lightweight display/labeling scan used by the
/// host; the compiler remains the authoritative validator.
pub fn template_has_script(source: &str) -> bool {
    let lower = source.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut cursor = 0;
    while cursor < bytes.len() {
        if lower[cursor..].starts_with("<!--") {
            cursor = lower[cursor + 4..]
                .find("-->")
                .map(|end| cursor + 4 + end + 3)
                .unwrap_or(bytes.len());
            continue;
        }
        let Some(relative_open) = lower[cursor..].find("<script") else {
            return false;
        };
        let open = cursor + relative_open;
        let after_name = open + "<script".len();
        let boundary = bytes
            .get(after_name)
            .is_none_or(|byte| byte.is_ascii_whitespace() || matches!(byte, b'>' | b'/'));
        if !boundary {
            cursor = after_name;
            continue;
        }
        let Some(tag_end) = find_tag_end(&lower, after_name) else {
            return false;
        };
        let header = &lower[after_name..tag_end];
        if attribute_has_value(header, "src") {
            return true;
        }
        let content_start = tag_end + 1;
        let content_end = lower[content_start..]
            .find("</script")
            .map(|end| content_start + end)
            .unwrap_or(bytes.len());
        if source[content_start..content_end.min(source.len())]
            .trim()
            .is_empty()
        {
            cursor = content_end;
            continue;
        }
        return true;
    }
    false
}

fn find_tag_end(input: &str, start: usize) -> Option<usize> {
    let bytes = input.as_bytes();
    let mut quote = None;
    for (index, byte) in bytes.iter().enumerate().skip(start) {
        match (quote, *byte) {
            (None, b'\'') => quote = Some(b'\''),
            (None, b'"') => quote = Some(b'"'),
            (Some(active), byte) if byte == active => quote = None,
            (None, b'>') => return Some(index),
            _ => {}
        }
    }
    None
}

fn attribute_has_value(header: &str, name: &str) -> bool {
    for (index, _) in header.match_indices(name) {
        let before = index
            .checked_sub(1)
            .and_then(|position| header.as_bytes().get(position));
        if before.is_some_and(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')) {
            continue;
        }
        let mut rest = header[index + name.len()..].trim_start();
        if before.is_none() || before.is_some_and(|byte| byte.is_ascii_whitespace()) {
            if let Some(stripped) = rest.strip_prefix('=') {
                rest = stripped.trim_start();
                if rest.starts_with('"') || rest.starts_with('\'') {
                    return rest.len() > 1;
                }
                return !rest.is_empty();
            }
        }
    }
    false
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

    #[test]
    fn script_detection_covers_src_content_empty_and_comments() {
        assert!(template_has_script(
            r#"<template><p>x</p></template><script setup>const x = 1;</script>"#
        ));
        assert!(template_has_script(
            r#"<script src="./widget.js"></script><template><p>x</p></template>"#
        ));
        assert!(!template_has_script(
            r#"<script setup>   </script><template><p>x</p></template>"#
        ));
        assert!(!template_has_script(
            r#"<!-- <script>const x = 1;</script> --><template><p>x</p></template>"#
        ));
        assert!(!template_has_script("<template><p>x</p></template>"));
    }

    #[test]
    fn starter_templates_and_behaviors_cover_the_same_kinds() {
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
            assert!(default_template(kind).is_some(), "{kind}");
            assert!(default_behavior(kind, "preview").is_some(), "{kind}");
        }
        assert!(default_template("unknown").is_none());
        assert!(default_behavior("unknown", "preview").is_none());
    }
}
