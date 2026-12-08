use super::*;
use std::sync::Arc;
use tiktools_plugin_loader::{PluginManager, PluginRoot, PluginSource};

struct NullEmitter;

impl crate::HostEmitter for NullEmitter {
    fn emit(&self, _message: crate::HostMessage) {}
}

/// A declarative plugin that contributes to every catalog section: an
/// action, an event type, a template, a CLI command, a page, a guide,
/// a UI descriptor and an autocomplete entry.
fn full_manifest(id: &str) -> Value {
    json!({
        "schemaVersion": 3,
        "id": id,
        "name": "Demo",
        "version": "1.2.3",
        "runtime": "declarative",
        "capabilities": ["events.publish"],
        "permissions": [],
        "actionTypes": [{
            "id": format!("{id}.run"),
            "title": {"default": "Run"},
            "fields": [{"key": "text", "type": "string", "title": {"default": "Text"}}]
        }],
        "eventTypes": [{"type": format!("{id}.ping"), "title": {"default": "Ping"}}],
        "templates": [{
            "templateVersion": 1,
            "id": "greet",
            "title": {"default": "Greet"},
            "actions": [{"name": "Say hi", "typeId": "core.log", "config": {"message": "hi"}}],
            "event": {"name": "On chat", "trigger": "tiktok.chat"}
        }],
        "cliCommands": [{
            "id": "run",
            "actionType": format!("{id}.run"),
            "description": "Run it"
        }],
        "pages": [{
            "id": "main",
            "title": {"default": "Demo"},
            "sections": [{"kind": "text", "text": {"default": "Hello"}}]
        }],
        "guides": [{
            "id": "first-run",
            "kind": "automation-action",
            "actionType": format!("{id}.run"),
            "title": {"default": "First run"},
            "description": {"default": "Learn the action"},
            "steps": [{
                "id": "editor",
                "target": {"kind": "editor"},
                "title": {"default": "Editor"},
                "description": {"default": "Fill the form"}
            }]
        }],
        "ui": {
            "apiVersion": 1,
            "mode": "declarative",
            "pages": [{
                "id": "main",
                "title": {"default": "Demo UI"},
                "body": {"type": "stack", "children": [{"type": "separator"}]}
            }]
        },
        "autocomplete": [{"id": "views", "prefixes": ["event.intel.comment."]}]
    })
}

fn core_with_plugins(label: &str, plugins: &[(&str, Value)]) -> (AppCore, std::path::PathBuf) {
    let root = std::env::temp_dir().join(format!(
        "tiktools-runtime-catalog-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    for (id, manifest) in plugins {
        let directory = root.join(id);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("plugin.json"), manifest.to_string()).unwrap();
    }
    let manager = PluginManager::new(vec![PluginRoot {
        path: root.clone(),
        source: PluginSource::Development,
    }]);
    manager.scan().unwrap();
    assert_eq!(manager.list().len(), plugins.len());
    let mut core = AppCore::new(Arc::new(NullEmitter));
    core.plugins = Arc::new(manager);
    (core, root)
}

fn section<'a>(snapshot: &'a Value, key: &str) -> &'a Vec<Value> {
    snapshot[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key} is an array"))
}

#[test]
fn available_plugin_contributes_to_every_catalog_section() {
    let (core, root) = core_with_plugins("full", &[("demo", full_manifest("demo"))]);
    let mut snapshot = json!({"plugins": []});
    core.merge_runtime_catalog(&mut snapshot);

    let expected: Vec<(&str, Value)> = vec![
        (
            "plugins",
            json!([
                {
                    "available": true,
                    "descriptor": {
                        "actionTypeIds": [
                            "demo.run"
                        ],
                        "dependency": {
                            "default": "declarative runtime",
                            "i18key": "plugin.dependency"
                        },
                        "description": {
                            "default": "Demo runtime plugin",
                            "i18key": "plugin.description"
                        },
                        "eventSubscriptions": [],
                        "eventTypeIds": [
                            "demo.ping"
                        ],
                        "guidedConnection": false,
                        "hasConnectionProbe": false,
                        "hasSettings": false,
                        "icon": null,
                        "id": "demo",
                        "longDescription": null,
                        "name": {
                            "default": "Demo",
                            "i18key": "plugin.name"
                        },
                        "permissions": [],
                        "source": "development",
                        "supportsTokenDiscovery": false,
                        "supportsTokenImport": false,
                        "supportsTokenProvisioning": false,
                        "tags": [],
                        "version": "1.2.3"
                    },
                    "enabled": true,
                    "installed": true,
                    "running": false,
                    "unavailableReason": null
                }
            ]),
        ),
        (
            "pluginTemplates",
            json!([
                {
                    "actions": [
                        {
                            "config": {
                                "message": "hi"
                            },
                            "name": "Say hi",
                            "typeId": "core.log"
                        }
                    ],
                    "event": {
                        "name": "On chat",
                        "trigger": "tiktok.chat"
                    },
                    "id": "demo/greet",
                    "pluginId": "demo",
                    "source": {
                        "kind": "plugin",
                        "pluginId": "demo"
                    },
                    "templateVersion": 1,
                    "title": {
                        "default": "Greet"
                    }
                }
            ]),
        ),
        (
            "pluginCliCommands",
            json!([
                {
                    "actionType": "demo.run",
                    "description": "Run it",
                    "id": "run",
                    "pluginId": "demo",
                    "source": {
                        "kind": "plugin",
                        "pluginId": "demo"
                    }
                }
            ]),
        ),
        (
            "pluginPages",
            json!([
                {
                    "id": "main",
                    "pluginId": "demo",
                    "sections": [
                        {
                            "kind": "text",
                            "text": {
                                "default": "Hello"
                            }
                        }
                    ],
                    "source": {
                        "kind": "plugin",
                        "pluginId": "demo"
                    },
                    "title": {
                        "default": "Demo"
                    }
                }
            ]),
        ),
        (
            "pluginGuides",
            json!([
                {
                    "actionType": "demo.run",
                    "description": {
                        "default": "Learn the action"
                    },
                    "id": "demo/first-run",
                    "kind": "automation-action",
                    "pluginId": "demo",
                    "source": {
                        "kind": "plugin",
                        "pluginId": "demo"
                    },
                    "steps": [
                        {
                            "description": {
                                "default": "Fill the form"
                            },
                            "id": "editor",
                            "target": {
                                "kind": "editor"
                            },
                            "title": {
                                "default": "Editor"
                            }
                        }
                    ],
                    "title": {
                        "default": "First run"
                    }
                }
            ]),
        ),
        (
            "pluginUis",
            json!([
                {
                    "apiVersion": 1,
                    "mode": "declarative",
                    "pages": [
                        {
                            "body": {
                                "children": [
                                    {
                                        "type": "separator"
                                    }
                                ],
                                "type": "stack"
                            },
                            "id": "main",
                            "title": {
                                "default": "Demo UI",
                                "i18key": ""
                            }
                        }
                    ],
                    "pluginId": "demo",
                    "source": {
                        "kind": "plugin",
                        "pluginId": "demo"
                    }
                }
            ]),
        ),
        (
            "autocompleteContributions",
            json!([
                {
                    "id": "demo/views",
                    "pluginId": "demo",
                    "prefixes": [
                        "event.intel.comment."
                    ],
                    "source": {
                        "kind": "plugin",
                        "pluginId": "demo"
                    }
                }
            ]),
        ),
        (
            "eventTypes",
            json!([
                {
                    "source": {
                        "kind": "plugin",
                        "pluginId": "demo"
                    },
                    "title": {
                        "default": "Ping"
                    },
                    "type": "demo.ping"
                }
            ]),
        ),
    ];
    for (key, value) in expected {
        assert_eq!(snapshot[key], value, "{key}");
    }
    // Builtin action types come first; the plugin's own descriptor is
    // stamped with its source and the manifest capabilities.
    let action_types = section(&snapshot, "actionTypes");
    assert_eq!(action_types.len(), builtin_action_types().len() + 1);
    assert_eq!(
        action_types.last(),
        Some(&json!({
            "fields": [
                {
                    "key": "text",
                    "title": {
                        "default": "Text"
                    },
                    "type": "string"
                }
            ],
            "id": "demo.run",
            "requiredCapabilities": [
                "events.publish"
            ],
            "source": {
                "kind": "plugin",
                "pluginId": "demo"
            },
            "title": {
                "default": "Run"
            }
        }))
    );
    assert_eq!(snapshot["translations"], builtin_translations());
    assert_eq!(
        snapshot["hostTemplates"],
        Value::Array(builtin_rule_templates())
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn disabled_plugin_keeps_its_types_but_drops_every_contribution() {
    let (core, root) = core_with_plugins("disabled", &[("demo", full_manifest("demo"))]);
    let mut snapshot = json!({
        "actions": [],
        "plugins": [{"id": "demo", "installed": true, "enabled": false}]
    });
    core.merge_runtime_catalog(&mut snapshot);

    for key in [
        "pluginTemplates",
        "pluginCliCommands",
        "pluginPages",
        "pluginGuides",
        "pluginUis",
        "autocompleteContributions",
    ] {
        assert_eq!(section(&snapshot, key), &Vec::<Value>::new(), "{key}");
    }
    // Types stay declared so existing automations still resolve them.
    assert_eq!(section(&snapshot, "eventTypes").len(), 1);
    assert_eq!(
        section(&snapshot, "actionTypes").len(),
        builtin_action_types().len() + 1
    );
    let plugins = section(&snapshot, "plugins");
    assert_eq!(plugins.len(), 1);
    assert_eq!(plugins[0]["installed"], json!(true));
    assert_eq!(plugins[0]["enabled"], json!(false));
    // Unrelated persisted keys survive the merge.
    assert_eq!(snapshot["actions"], json!([]));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn invalid_contributions_are_skipped_without_breaking_the_snapshot() {
    let mut manifest = full_manifest("demo");
    manifest["templates"] = json!([{"templateVersion": 2, "id": "bad"}]);
    manifest["pages"] =
        json!([{"id": "bad", "title": {"default": "Bad"}, "sections": [{"kind": "script"}]}]);
    manifest["guides"] = json!([{"id": "bad", "kind": "automation-action"}]);
    manifest["eventTypes"] = json!([
        {"type": "demo.ping", "title": {"default": "Ping"}},
        {"type": "demo.untitled"},
        {"type": "tiktok.chat", "title": {"default": "Reserved"}}
    ]);
    manifest["autocomplete"] = json!([
        {"id": "views", "prefixes": ["event.intel.comment."]},
        {"id": "hijack", "prefixes": ["event.data."]}
    ]);
    let (core, root) = core_with_plugins("invalid", &[("demo", manifest)]);
    let mut snapshot = json!({});
    core.merge_runtime_catalog(&mut snapshot);

    for key in ["pluginTemplates", "pluginPages", "pluginGuides"] {
        assert_eq!(section(&snapshot, key), &Vec::<Value>::new(), "{key}");
    }
    let event_types: Vec<&str> = section(&snapshot, "eventTypes")
        .iter()
        .filter_map(|entry| entry["type"].as_str())
        .collect();
    assert_eq!(event_types, ["demo.ping"]);
    let autocomplete: Vec<&str> = section(&snapshot, "autocompleteContributions")
        .iter()
        .filter_map(|entry| entry["id"].as_str())
        .collect();
    assert_eq!(autocomplete, ["demo/views"]);
    // The plugin descriptor lists only the event types that were stamped.
    assert_eq!(
        snapshot["plugins"][0]["descriptor"]["eventTypeIds"],
        json!(["demo.ping"])
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_later_plugin_overrides_an_event_type_declared_earlier() {
    let declare = |id: &str| {
        let mut manifest = full_manifest(id);
        manifest["eventTypes"] = json!([{"type": "shared.ping", "title": {"default": id}}]);
        manifest
    };
    let (core, root) = core_with_plugins(
        "override",
        &[("alpha", declare("alpha")), ("zeta", declare("zeta"))],
    );
    let mut snapshot = json!({});
    core.merge_runtime_catalog(&mut snapshot);
    assert_eq!(
        snapshot["eventTypes"],
        json!([{
            "type": "shared.ping",
            "title": {"default": "zeta"},
            "source": {"kind": "plugin", "pluginId": "zeta"}
        }])
    );
    let ids: Vec<&str> = section(&snapshot, "plugins")
        .iter()
        .filter_map(|plugin| plugin["descriptor"]["id"].as_str())
        .collect();
    assert_eq!(ids, ["alpha", "zeta"]);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_non_object_snapshot_is_replaced_by_the_empty_snapshot() {
    let (core, root) = core_with_plugins("replace", &[("demo", full_manifest("demo"))]);
    let mut snapshot = json!("corrupt");
    core.merge_runtime_catalog(&mut snapshot);
    assert_eq!(snapshot, empty_behavior_snapshot());
    std::fs::remove_dir_all(root).unwrap();
}
