use super::{
    AppCore, HostMessage, Value, builtin_action_types, builtin_rule_templates, builtin_translations,
    empty_behavior_snapshot, is_identifier, json, localized,
};

impl AppCore {
    pub(super) fn emit_persisted_workflows(&self) {
        #[cfg(feature = "persistence")]
        let workflows = match self.workflow_list() {
            Ok(workflows) => workflows,
            Err(error) => {
                self.emit(HostMessage::AutomationError {
                    message: error.message().to_owned(),
                });
                Vec::new()
            }
        };
        #[cfg(not(feature = "persistence"))]
        let workflows = Vec::new();
        self.emit(HostMessage::AutomationWorkflows { workflows });
    }

    pub(super) fn emit_persisted_gifts(&self) {
        self.emit(HostMessage::GiftCatalog {
            gifts: self.gift_catalog(),
        });
    }

    pub(super) fn emit_persisted_behavior(&self) {
        // Same authoritative path as the control API; the WebView only adds
        // UI-shaped error reporting around it.
        #[cfg(feature = "persistence")]
        if let Err(error) = self.db.load_behavior_snapshot() {
            self.emit(HostMessage::AutomationError {
                message: error.to_string(),
            });
        }
        self.emit(HostMessage::Behavior {
            snapshot: self.behavior_snapshot(),
        });
    }

    /// Loads only the persisted records needed by the asynchronous hotkey
    /// projection. Runtime catalog entries are deliberately not required.
    pub(super) fn load_behavior_snapshot_for_hotkey_sync(&self) -> serde_json::Value {
        #[cfg(feature = "persistence")]
        {
            self.automation.owner_hotkey_snapshot()
        }
        #[cfg(not(feature = "persistence"))]
        {
            empty_behavior_snapshot()
        }
    }

    pub(super) fn merge_runtime_catalog(&self, snapshot: &mut serde_json::Value) {
        let Some(object) = snapshot.as_object_mut() else {
            *snapshot = empty_behavior_snapshot();
            return;
        };

        let persisted_plugins = object
            .get("plugins")
            .and_then(serde_json::Value::as_array)
            .cloned()
            .unwrap_or_default();

        let mut catalog = RuntimeCatalog::builtin();
        for plugin in self.plugins.list() {
            catalog.add_plugin(&persisted_plugins, &plugin);
        }
        catalog.write_into(object);
    }

    pub(super) fn emit_plugin_settings(&self, id: &str) {
        match self.plugin_settings(id) {
            Ok(settings) => self.emit(HostMessage::PluginSettings {
                id: settings.plugin_id,
                schema: settings.schema,
                ui_hints: settings.ui_hints,
                values: Value::Object(settings.values.into_iter().collect()),
            }),
            Err(error) => self.emit(HostMessage::BehaviorError {
                message: error.message().to_owned(),
            }),
        }
    }

    pub(super) fn save_plugin_settings(
        &self,
        id: &str,
        values: std::collections::BTreeMap<String, Value>,
    ) {
        match self.plugin_settings_save(id, values) {
            Ok(settings) => self.emit(HostMessage::PluginSettings {
                id: settings.plugin_id,
                schema: settings.schema,
                ui_hints: settings.ui_hints,
                values: Value::Object(settings.values.into_iter().collect()),
            }),
            Err(error) => self.emit(HostMessage::BehaviorError {
                message: error.message().to_owned(),
            }),
        }
    }

    pub(super) fn save_behavior_record(&self, table: &str, value: serde_json::Value) {
        let Some(kind) = automation_kind_from_table(table) else {
            self.emit(HostMessage::AutomationError {
                message: format!("unknown behavior table `{table}`"),
            });
            return;
        };
        if let Err(error) = self.automation_save(kind, &value) {
            self.emit(HostMessage::AutomationError {
                message: error.message().to_owned(),
            });
        } else {
            self.emit_persisted_behavior();
        }
    }

    pub(super) fn delete_behavior_record(&self, table: &str, id: &str) {
        let Some(kind) = automation_kind_from_table(table) else {
            self.emit(HostMessage::AutomationError {
                message: format!("unknown behavior table `{table}`"),
            });
            return;
        };
        if let Err(error) = self.automation_delete(kind, id) {
            self.emit(HostMessage::AutomationError {
                message: error.message().to_owned(),
            });
        } else {
            self.emit_persisted_behavior();
        }
    }

    pub(super) fn set_behavior_enabled(&self, table: &str, id: &str, enabled: bool) {
        let Some(kind) = automation_kind_from_table(table) else {
            self.emit(HostMessage::AutomationError {
                message: format!("unknown behavior table `{table}`"),
            });
            return;
        };
        if let Err(error) = self.automation_set_enabled(kind, id, enabled) {
            self.emit(HostMessage::AutomationError {
                message: error.message().to_owned(),
            });
        } else {
            self.emit_persisted_behavior();
        }
    }
}

type PluginManifest = tiktools_plugin_api::manifest::PluginManifest;

/// The plugin-derived sections of the behavior snapshot, collected while the
/// catalog's plugins are visited in order.
struct RuntimeCatalog {
    action_types: Vec<Value>,
    event_types: std::collections::BTreeMap<String, Value>,
    translations: Value,
    plugin_templates: Vec<Value>,
    plugin_cli_commands: Vec<Value>,
    plugin_pages: Vec<Value>,
    plugin_guides: Vec<Value>,
    plugin_uis: Vec<Value>,
    autocomplete: Vec<Value>,
    plugins: Vec<Value>,
}

/// `{"kind": "plugin", "pluginId": ...}`: the host-owned provenance stamp.
fn plugin_source(manifest: &PluginManifest) -> Value {
    json!({"kind": "plugin", "pluginId": manifest.id})
}

/// Adds the host-owned `pluginId` and `source` identity to a descriptor.
fn stamp_plugin_identity(stamped: &mut serde_json::Map<String, Value>, manifest: &PluginManifest) {
    stamped.insert("pluginId".to_owned(), Value::String(manifest.id.clone()));
    stamped.insert("source".to_owned(), plugin_source(manifest));
}

/// The persisted `(installed, enabled)` state of one plugin; both default to
/// true for a plugin the snapshot has never recorded.
fn persisted_plugin_state(persisted_plugins: &[Value], plugin_id: &str) -> (bool, bool) {
    let state = persisted_plugins
        .iter()
        .find(|value| value.get("id").and_then(serde_json::Value::as_str) == Some(plugin_id));
    let installed = state
        .and_then(|value| value.get("installed"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(true);
    let enabled = state
        .and_then(|value| value.get("enabled"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(true);
    (installed, enabled)
}

impl RuntimeCatalog {
    fn builtin() -> Self {
        Self {
            action_types: builtin_action_types(),
            event_types: std::collections::BTreeMap::new(),
            translations: builtin_translations(),
            plugin_templates: Vec::new(),
            plugin_cli_commands: Vec::new(),
            plugin_pages: Vec::new(),
            plugin_guides: Vec::new(),
            plugin_uis: Vec::new(),
            autocomplete: Vec::new(),
            plugins: Vec::new(),
        }
    }

    fn add_plugin(
        &mut self,
        persisted_plugins: &[Value],
        plugin: &tiktools_plugin_loader::DiscoveredPlugin,
    ) {
        let (installed, enabled) = persisted_plugin_state(persisted_plugins, &plugin.manifest.id);
        let event_type_ids = self.add_event_types(&plugin.manifest);
        self.plugins
            .push(plugin_entry(plugin, installed, enabled, event_type_ids));

        // Templates and pages surface only while their plugin is
        // installed, enabled, and available, so disabling or uninstalling
        // a plugin removes its modal entries and nav tabs on the next
        // snapshot.
        if installed && enabled && plugin.available {
            self.add_contributions(&plugin.manifest, installed, enabled, plugin.available);
        }
        self.add_action_types(&plugin.manifest);
    }

    /// Registers the plugin's valid event types and returns their ids.
    fn add_event_types(&mut self, manifest: &PluginManifest) -> Vec<String> {
        let mut event_type_ids = Vec::new();
        for descriptor in &manifest.event_types {
            let Some((event_type, entry)) =
                stamp_plugin_event_type(&manifest.id, descriptor.clone())
            else {
                tracing::warn!(plugin = %manifest.id, "plugin event type is invalid; skipped");
                continue;
            };
            if event_type != tiktools_live::INGEST_EVENT_TYPE {
                if self.event_types.insert(event_type.clone(), entry).is_some() {
                    tracing::warn!(plugin = %manifest.id, event_type = %event_type, "plugin event type overrides an earlier declaration");
                }
                if !event_type_ids.contains(&event_type) {
                    event_type_ids.push(event_type);
                }
            }
        }
        event_type_ids
    }

    /// Everything that rides the install/enable/availability gate.
    fn add_contributions(
        &mut self,
        manifest: &PluginManifest,
        installed: bool,
        enabled: bool,
        available: bool,
    ) {
        // Translation catalogs ride the same availability gate as
        // templates and pages: disabling or uninstalling a plugin
        // drops its messages from the next snapshot. Keys are already
        // namespaced under the plugin id at manifest parse time, and
        // host-owned keys always win a collision.
        merge_plugin_translations(&mut self.translations, manifest);
        self.plugin_cli_commands
            .extend(stamp_cli_commands(manifest));
        self.plugin_templates.extend(stamp_templates(manifest));
        self.plugin_pages.extend(stamp_pages(manifest));
        self.plugin_guides.extend(stamp_guides(manifest));
        self.plugin_uis.extend(stamp_ui(manifest));
        // Autocomplete contributions ride the same availability gate:
        // disabling or uninstalling a plugin removes its suggestions
        // from the editor on the next snapshot.
        self.autocomplete.extend(merge_plugin_autocomplete(
            &manifest.id,
            &manifest.autocomplete,
            installed,
            enabled,
            available,
        ));
    }

    fn add_action_types(&mut self, manifest: &PluginManifest) {
        for descriptor in &manifest.action_types {
            let Some(mut descriptor) = descriptor.as_object().cloned() else {
                continue;
            };
            let Some(id) = descriptor.get("id").and_then(serde_json::Value::as_str) else {
                continue;
            };
            if !is_identifier(id) {
                tracing::warn!(plugin = %manifest.id, action = %id, "plugin action id is invalid");
                continue;
            }
            descriptor.insert("source".to_owned(), plugin_source(manifest));
            if !descriptor.contains_key("requiredCapabilities") {
                descriptor.insert(
                    "requiredCapabilities".to_owned(),
                    Value::Array(
                        manifest
                            .capabilities
                            .iter()
                            .cloned()
                            .map(Value::String)
                            .collect(),
                    ),
                );
            }
            self.action_types.push(Value::Object(descriptor));
        }
    }

    fn write_into(self, object: &mut serde_json::Map<String, Value>) {
        object.insert("actionTypes".to_owned(), Value::Array(self.action_types));
        let event_types: Vec<Value> = self.event_types.into_values().collect();
        tracing::debug!(
            count = event_types.len(),
            "merged plugin event types into behavior snapshot"
        );
        object.insert("eventTypes".to_owned(), Value::Array(event_types));
        object.insert("plugins".to_owned(), Value::Array(self.plugins));
        object.insert(
            "pluginTemplates".to_owned(),
            Value::Array(self.plugin_templates),
        );
        object.insert(
            "pluginCliCommands".to_owned(),
            Value::Array(self.plugin_cli_commands),
        );
        object.insert("pluginPages".to_owned(), Value::Array(self.plugin_pages));
        object.insert("pluginGuides".to_owned(), Value::Array(self.plugin_guides));
        object.insert("pluginUis".to_owned(), Value::Array(self.plugin_uis));
        object.insert(
            "autocompleteContributions".to_owned(),
            Value::Array(self.autocomplete),
        );
        object.insert("translations".to_owned(), self.translations);
        // Host-owned rule templates ride the snapshot like the rest of the
        // builtin catalog: same documents for the WebView, the CLI and any
        // future registry sync, instead of a frontend-hardcoded list.
        object.insert(
            "hostTemplates".to_owned(),
            Value::Array(builtin_rule_templates()),
        );
    }
}

/// The plugin's row in the snapshot's `plugins` list.
fn plugin_entry(
    plugin: &tiktools_plugin_loader::DiscoveredPlugin,
    installed: bool,
    enabled: bool,
    event_type_ids: Vec<String>,
) -> Value {
    let dependency = format!("{} runtime", plugin.manifest.runtime);
    let description = plugin
        .manifest
        .description
        .clone()
        .unwrap_or_else(|| format!("{} runtime plugin", plugin.manifest.name));
    let action_ids = plugin
        .manifest
        .action_types
        .iter()
        .filter_map(|value| value.get("id").and_then(serde_json::Value::as_str))
        .map(ToOwned::to_owned)
        .collect::<Vec<_>>();
    json!({
        "descriptor": {
            "id": plugin.manifest.id,
            "source": match plugin.source {
                tiktools_plugin_loader::PluginSource::Builtin => "builtin",
                tiktools_plugin_loader::PluginSource::User => "user",
                tiktools_plugin_loader::PluginSource::Development => "development",
            },
            "name": localized(&plugin.manifest.name, "plugin.name"),
            "version": plugin.manifest.version,
            "description": localized(&description, "plugin.description"),
            "longDescription": plugin.manifest.long_description.as_deref().map(|long| localized(long, "plugin.longDescription")),
            "icon": plugin.manifest.icon,
            "tags": plugin.manifest.tags,
            "dependency": localized(&dependency, "plugin.dependency"),
            "permissions": plugin.manifest.permissions,
            "eventSubscriptions": plugin.manifest.event_subscriptions,
            "actionTypeIds": action_ids,
            "eventTypeIds": event_type_ids,
            "hasSettings": plugin.manifest.settings_schema.is_some(),
            "hasConnectionProbe": plugin.manifest.http.as_ref().and_then(|http| http.get("health")).is_some(),
            "guidedConnection": crate::services::declarative_http::uses_guided_connection(&plugin.manifest),
            "supportsTokenProvisioning": crate::services::token_provision::supports_token_provisioning(&plugin.manifest),
            "supportsTokenImport": crate::services::token_import::supports_token_import(&plugin.manifest),
            "supportsTokenDiscovery": crate::services::token_import::supports_token_import(&plugin.manifest) && plugin.manifest.http.as_ref().and_then(|http|http.pointer("/tokenImport/discovery")).is_some()
        },
        "installed": installed,
        "enabled": enabled,
        "running": plugin.running,
        "available": plugin.available,
        "unavailableReason": plugin.reason
    })
}

/// CLI commands are declarative projections of the plugin's own
/// actions. The host stamps ownership; the CLI resolves
/// `<pluginId> <commandId>` against this list and invokes the
/// action through the existing, ownership-checked RPC.
fn stamp_cli_commands(manifest: &PluginManifest) -> Vec<Value> {
    let mut stamped_commands = Vec::new();
    for command in &manifest.cli_commands {
        let Some(mut stamped) = command.as_object().cloned() else {
            continue;
        };
        stamp_plugin_identity(&mut stamped, manifest);
        stamped_commands.push(Value::Object(stamped));
    }
    stamped_commands
}

fn stamp_templates(manifest: &PluginManifest) -> Vec<Value> {
    let mut stamped_templates = Vec::new();
    for template in &manifest.templates {
        if tiktools_plugin_api::manifest::validate_plugin_template(template).is_err() {
            tracing::warn!(plugin = %manifest.id, "plugin template is invalid; skipped");
            continue;
        }
        let Some(mut stamped) = template.as_object().cloned() else {
            continue;
        };
        let namespaced = stamped
            .get("id")
            .and_then(Value::as_str)
            .map(|id| format!("{}/{}", manifest.id, id));
        if let Some(namespaced) = namespaced {
            stamped.insert("id".to_owned(), Value::String(namespaced));
        }
        stamp_plugin_identity(&mut stamped, manifest);
        stamped_templates.push(Value::Object(stamped));
    }
    stamped_templates
}

fn stamp_pages(manifest: &PluginManifest) -> Vec<Value> {
    let mut stamped_pages = Vec::new();
    for page in &manifest.pages {
        if tiktools_plugin_api::manifest::validate_plugin_page(page).is_err() {
            tracing::warn!(plugin = %manifest.id, "plugin page is invalid; skipped");
            continue;
        }
        let Some(mut stamped) = page.as_object().cloned() else {
            continue;
        };
        stamp_plugin_identity(&mut stamped, manifest);
        stamped_pages.push(Value::Object(stamped));
    }
    stamped_pages
}

fn stamp_guides(manifest: &PluginManifest) -> Vec<Value> {
    let mut stamped_guides = Vec::new();
    for guide in &manifest.guides {
        if tiktools_plugin_api::manifest::validate_plugin_guide(guide, &manifest.action_types)
            .is_err()
        {
            tracing::warn!(plugin = %manifest.id, "plugin guide is invalid; skipped");
            continue;
        }
        let Some(mut stamped) = guide.as_object().cloned() else {
            continue;
        };
        if let Some(id) = stamped.get("id").and_then(Value::as_str) {
            stamped.insert(
                "id".to_owned(),
                Value::String(format!("{}/{id}", manifest.id)),
            );
        }
        stamp_plugin_identity(&mut stamped, manifest);
        stamped_guides.push(Value::Object(stamped));
    }
    stamped_guides
}

/// Typed `ui` descriptors were validated at discovery; the
/// stamp only adds host-owned identity. Serialization of the
/// validated struct cannot fail, but a failure must never
/// break the whole snapshot.
fn stamp_ui(manifest: &PluginManifest) -> Option<Value> {
    let ui = manifest.ui.as_ref()?;
    match serde_json::to_value(ui) {
        Ok(Value::Object(mut stamped)) => {
            stamp_plugin_identity(&mut stamped, manifest);
            Some(Value::Object(stamped))
        }
        _ => {
            tracing::warn!(plugin = %manifest.id, "plugin ui is invalid; skipped");
            None
        }
    }
}

/// Maps the legacy behavior table names onto control operation kinds.
/// Callers only ever pass the two constants below; anything else is a bug.
pub(super) fn automation_kind_from_table(table: &str) -> Option<crate::control::AutomationKind> {
    match table {
        "behavior_events" => Some(crate::control::AutomationKind::Event),
        "behavior_actions" => Some(crate::control::AutomationKind::Action),
        _ => None,
    }
}

/// Validates one manifest `eventTypes` entry and stamps its plugin source.
/// Returns the event type plus the snapshot-ready entry, or `None` when the
/// entry is invalid (the catalog merge warns and skips it).
pub(super) fn stamp_plugin_event_type(
    plugin_id: &str,
    descriptor: Value,
) -> Option<(String, Value)> {
    if tiktools_plugin_api::manifest::validate_event_type(&descriptor).is_err() {
        return None;
    }
    let mut entry = descriptor.as_object()?.clone();
    let event_type = entry.get("type").and_then(Value::as_str)?.to_owned();
    entry.insert(
        "source".to_owned(),
        json!({"kind": "plugin", "pluginId": plugin_id}),
    );
    Some((event_type, Value::Object(entry)))
}

/// Merges one plugin's manifest `autocomplete` section into snapshot-ready
/// contributions. Entries surface only while the plugin is installed,
/// enabled, and available; invalid entries are skipped with a warning, so
/// one bad entry never breaks the whole snapshot.
fn merge_plugin_autocomplete(
    plugin_id: &str,
    entries: &[Value],
    installed: bool,
    enabled: bool,
    available: bool,
) -> Vec<Value> {
    if !(installed && enabled && available) {
        return Vec::new();
    }
    entries
        .iter()
        .filter_map(|entry| {
            let stamped = stamp_plugin_autocomplete(plugin_id, entry.clone());
            if stamped.is_none() {
                tracing::warn!(plugin = %plugin_id, "plugin autocomplete entry is invalid; skipped");
            }
            stamped
        })
        .collect()
}

/// Validates one manifest `autocomplete` entry against the plugin's own
/// namespace and stamps host-owned identity (namespaced id, plugin id,
/// source). Returns the snapshot-ready entry, or `None` when invalid (the
/// catalog merge warns and skips it).
pub(super) fn stamp_plugin_autocomplete(plugin_id: &str, descriptor: Value) -> Option<Value> {
    if tiktools_plugin_api::manifest::validate_plugin_autocomplete(plugin_id, &descriptor).is_err()
    {
        return None;
    }
    let mut stamped = descriptor.as_object()?.clone();
    let namespaced = stamped
        .get("id")
        .and_then(Value::as_str)
        .map(|id| format!("{plugin_id}/{id}"));
    if let Some(namespaced) = namespaced {
        stamped.insert("id".to_owned(), Value::String(namespaced));
    }
    stamped.insert("pluginId".to_owned(), Value::String(plugin_id.to_owned()));
    stamped.insert(
        "source".to_owned(),
        json!({"kind": "plugin", "pluginId": plugin_id}),
    );
    Some(Value::Object(stamped))
}

/// Merges one plugin's translation catalog into the snapshot-wide catalog.
/// Keys were namespaced under the plugin id at manifest parse time, so two
/// plugins can never collide; a key already present (host-owned builtins or
/// an earlier plugin) always wins, which keeps host messages unoverridable.
fn merge_plugin_translations(
    catalog: &mut Value,
    manifest: &tiktools_plugin_api::manifest::PluginManifest,
) {
    if manifest.translations.is_empty() {
        return;
    }
    let Some(root) = catalog.as_object_mut() else {
        return;
    };
    for (locale, messages) in &manifest.translations {
        let entry = root.entry(locale.clone()).or_insert_with(|| json!({}));
        let Some(target) = entry.as_object_mut() else {
            continue;
        };
        for (key, text) in messages {
            if target.contains_key(key) {
                tracing::warn!(plugin = %manifest.id, key = %key, "plugin translation collides with an existing key; skipped");
                continue;
            }
            target.insert(key.clone(), Value::String(text.clone()));
        }
    }
}

#[cfg(test)]
mod persistence_tests {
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
                    "path": "event.intel.providers.textintel.comment.moderation.blocked",
                    "kind": "boolean",
                    "label": {"default": "Moderation blocked"}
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
}

#[cfg(test)]
mod translation_merge_tests {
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
}

#[cfg(test)]
mod runtime_catalog_tests {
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
}
