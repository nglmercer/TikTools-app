use super::*;
use serde_json::{json, Value};

#[test]
fn stamps_valid_event_types_and_rejects_reserved_ones() {
    let (event_type, entry) = stamp_plugin_event_type(
        "hotkeys",
        json!({"type": "hotkey.pressed", "title": {"default": "Hotkey pressed"}}),
    )
    .expect("valid entry should stamp");
    assert_eq!(event_type, "hotkey.pressed");
    assert_eq!(
        entry.get("source"),
        Some(&json!({"kind": "plugin", "pluginId": "hotkeys"}))
    );
    assert!(stamp_plugin_event_type(
        "hotkeys",
        json!({"type": "tiktok.chat", "title": {"default": "Chat"}}),
    )
    .is_none());
    assert!(stamp_plugin_event_type("hotkeys", json!({"type": "hotkey.pressed"}),).is_none());
}

#[test]
fn stamps_valid_autocomplete_entries_with_host_identity() {
    let entry = stamp_plugin_autocomplete(
        "textintel",
        json!({
            "id": "stable-views",
            "prefixes": ["event.intel.comment."],
            "fields": [{
                "path": "event.intel.providers.textintel.comment.spam.calibrated",
                "kind": "boolean",
                "label": {"default": "Spam calibrated"}
            }],
            "triggers": ["tiktok.chat"]
        }),
    )
    .expect("valid entry should stamp");
    assert_eq!(
        entry.get("id").and_then(Value::as_str),
        Some("textintel/stable-views")
    );
    assert_eq!(
        entry.get("pluginId").and_then(Value::as_str),
        Some("textintel")
    );
    assert_eq!(
        entry.get("source"),
        Some(&json!({"kind": "plugin", "pluginId": "textintel"}))
    );
    // Claims are preserved untouched; only identity is stamped.
    assert_eq!(
        entry.get("prefixes"),
        Some(&json!(["event.intel.comment."]))
    );
    // Core paths, foreign namespaces, and malformed entries are dropped.
    for descriptor in [
        json!({"id": "core", "prefixes": ["event.data."]}),
        json!({"id": "foreign", "prefixes": ["event.intel.providers.other."]}),
        json!({"id": "processing", "paths": ["event.intel.processing.status"]}),
        json!({"id": "empty"}),
        json!({"prefixes": ["event.intel.comment."]}),
    ] {
        assert!(
            stamp_plugin_autocomplete("textintel", descriptor).is_none(),
            "invalid entry should not stamp"
        );
    }
}

#[test]
fn autocomplete_merge_is_gated_on_plugin_availability() {
    let entries = vec![
        json!({"id": "stable-views", "prefixes": ["event.intel.comment."]}),
        json!({"id": "hijack", "prefixes": ["event.data."]}),
    ];
    let merged = merge_plugin_autocomplete("textintel", &entries, true, true, true);
    // The valid entry stamps; the invalid one is skipped, never fatal.
    assert_eq!(merged.len(), 1);
    assert_eq!(
        merged[0].get("id").and_then(Value::as_str),
        Some("textintel/stable-views")
    );
    // Any inactive flag removes every contribution from the snapshot.
    for (installed, enabled, available) in [
        (false, true, true),
        (true, false, true),
        (true, true, false),
    ] {
        assert!(
            merge_plugin_autocomplete("textintel", &entries, installed, enabled, available)
                .is_empty(),
            "inactive plugin should contribute nothing"
        );
    }
}
