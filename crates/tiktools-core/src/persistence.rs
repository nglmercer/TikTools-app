use super::{
    builtin_action_types, builtin_rule_templates, builtin_translations, empty_behavior_snapshot,
    is_identifier, json, localized, AppCore, HostMessage, Value,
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
mod persistence_tests;
#[cfg(test)]
mod runtime_catalog_tests;
#[cfg(test)]
mod translation_merge_tests;
