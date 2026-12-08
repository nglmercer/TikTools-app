use super::*;
use serde_json::json;
use tiktools_plugin_api::manifest::PluginManifest;

fn manifest_with_translations(translations: serde_json::Value) -> PluginManifest {
    PluginManifest::from_json_str(
        &json!({
            "schemaVersion": 3,
            "id": "demo.tts",
            "name": "Demo",
            "version": "1.0.0",
            "runtime": "declarative",
            "translations": translations
        })
        .to_string(),
    )
    .expect("test manifest parses")
}

#[test]
fn plugin_translations_merge_into_the_snapshot_catalog() {
    let manifest = manifest_with_translations(json!({
        "es": {"demo.tts.speak.title": "Hablar"},
        // Locales the host does not ship still merge: clients decide
        // which catalogs they activate.
        "de": {"demo.tts.speak.title": "Sprechen"}
    }));
    let mut catalog = crate::services::builtin_translations();
    merge_plugin_translations(&mut catalog, &manifest);
    assert_eq!(
        catalog.pointer("/es/demo.tts.speak.title"),
        Some(&json!("Hablar"))
    );
    assert_eq!(
        catalog.pointer("/de/demo.tts.speak.title"),
        Some(&json!("Sprechen"))
    );
    // Builtin keys stay untouched.
    assert_eq!(
        catalog.pointer("/es/automation.action.core.delay.title"),
        Some(&json!("Esperar"))
    );
}

#[test]
fn host_owned_keys_win_against_plugin_entries() {
    // A plugin whose id is a host-key prefix (`automation`) passes
    // manifest validation, yet the merge never lets it override the
    // host's own messages.
    let manifest = PluginManifest::from_json_str(
        &json!({
            "schemaVersion": 3,
            "id": "automation",
            "name": "Squatter",
            "version": "1.0.0",
            "runtime": "declarative",
            "translations": {
                "en": {"automation.action.core.delay.title": "Squatted"}
            }
        })
        .to_string(),
    )
    .expect("test manifest parses");
    let mut catalog = crate::services::builtin_translations();
    merge_plugin_translations(&mut catalog, &manifest);
    assert_eq!(
        catalog.pointer("/en/automation.action.core.delay.title"),
        Some(&json!("Wait"))
    );
}
