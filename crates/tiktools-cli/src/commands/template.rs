//! `template` commands: JSON rule templates and profiles for behavior.
//!
//! Templates instantiate actions+events from data files; profiles bundle
//! several templates with shared params (e.g. the Minecraft CommandAPI
//! host/port). Imported documents are also stored in the `behavior.
//! templates.custom` app.state gallery shared with the web template modal,
//! so CLI and UI stay in one library.

use std::collections::BTreeSet;

use serde_json::{Map, Value};
use tiktools_client::{
    TikToolsClient,
    automation_library::{
        OwnerLibraryAcknowledgement, OwnerLibraryEntry, OwnerLibraryMutation, OwnerLibraryProfile,
        OwnerLibrarySnapshot, OwnerLibrarySubmit,
    },
};
use tiktools_control_api::ClientError;
use tiktools_core::services::templates::{
    RuleTemplate, TemplateInstantiationBudget, TemplateInstantiationError,
    instantiate_template_bounded, merge_params, param_defaults, parse_profile, parse_rule_template,
    parse_rule_template_list, template_requirements,
};

use super::args::{flag_value, flag_values, positional, split_first};
use super::spec::{DomainSpec, VerbSpec};
use super::{CommandError, result_value};

/// Built-in triggers mirrored from the web `BUILTIN_EVENT_TYPES` contract.
/// Advisory only: the host owns trigger validation at create time.
const BUILTIN_TRIGGERS: &[&str] = &[
    "tiktok.chat",
    "tiktok.gift",
    "tiktok.like",
    "tiktok.follow",
    "tiktok.share",
    "tiktok.repost",
    "tiktok.join",
    "tiktok.social",
    "tiktok.room_stats",
    "tiktok.connected",
    "tiktok.disconnected",
    "live.chat",
    "live.follow",
    "live.subscription",
    "live.gift",
    "live.like",
    "live.share",
    "live.join",
    "live.room_stats",
    "live.connected",
    "live.disconnected",
    "points.awarded",
    "plugin.emit",
];

const MAX_TEMPLATE_FILE_BYTES: u64 = 262_144;

pub enum Command {
    Import {
        path: String,
        from_catalog: Option<String>,
        params: Map<String, Value>,
        event_name: Option<String>,
        action_name: Option<String>,
        dry_run: bool,
        save: bool,
        disabled: bool,
    },
    Export {
        event_id: String,
        out: String,
        title: Option<String>,
        id: Option<String>,
    },
    List,
    Delete {
        template_id: String,
    },
    ProfileImport {
        path: String,
        params: Map<String, Value>,
        dry_run: bool,
        save: bool,
        disabled: bool,
    },
    ProfileExport {
        out: String,
        name: Option<String>,
    },
}

fn collect_params(rest: &[String]) -> Result<Map<String, Value>, CommandError> {
    let mut params = Map::new();
    for raw in flag_values(rest, "--param") {
        let (key, value) = raw
            .split_once('=')
            .ok_or_else(|| CommandError::Usage(format!("--param needs k=v, got `{raw}`")))?;
        if key.trim().is_empty() {
            return Err(CommandError::Usage(format!(
                "--param needs k=v, got `{raw}`"
            )));
        }
        let value: Value =
            serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_owned()));
        params.insert(key.to_owned(), value);
    }
    Ok(params)
}

const U_IMPORT: &str = "template import [<file>] [--from-catalog id] [--param k=v]... [--event-name n] [--action-name n] [--dry-run] [--no-save] [--disabled]";
const U_EXPORT: &str = "template export --event <id> --out <file> [--title t] [--id template-id]";
const U_DELETE: &str = "template delete <template-id>";
const U_PROFILE_IMPORT: &str =
    "template profile-import <file> [--param k=v]... [--dry-run] [--no-save] [--disabled]";
const U_PROFILE_EXPORT: &str = "template profile-export --out <file> [--name n]";

pub(crate) const SPEC: DomainSpec = DomainSpec {
    domain: "template",
    summary: "reusable automation templates and profiles",
    verbs: &[
        VerbSpec::new("import", U_IMPORT, "import a template as automation rules"),
        VerbSpec::new("export", U_EXPORT, "export an event rule as a template"),
        VerbSpec::new("list", "template list", "list templates in the gallery"),
        VerbSpec::new("delete", U_DELETE, "delete a template").destructive(),
        VerbSpec::new(
            "profile-import",
            U_PROFILE_IMPORT,
            "import a whole automation profile",
        ),
        VerbSpec::new(
            "profile-export",
            U_PROFILE_EXPORT,
            "export the automation profile",
        ),
    ],
};

pub fn parse(args: &[String]) -> Result<Command, CommandError> {
    let (verb, rest) = split_first(args, "template <verb> ...")?;
    let dry_run = rest.iter().any(|arg| arg == "--dry-run");
    let save = !rest.iter().any(|arg| arg == "--no-save");
    let disabled = rest.iter().any(|arg| arg == "--disabled");
    match verb {
        "import" => {
            let from_catalog = flag_value(rest, "--from-catalog");
            let path = if from_catalog.is_some() {
                positional(rest, 0, U_IMPORT).unwrap_or_default()
            } else {
                positional(rest, 0, U_IMPORT)?
            };
            Ok(Command::Import {
                path,
                from_catalog,
                params: collect_params(rest)?,
                event_name: flag_value(rest, "--event-name"),
                action_name: flag_value(rest, "--action-name"),
                dry_run,
                save,
                disabled,
            })
        }
        "export" => Ok(Command::Export {
            event_id: flag_value(rest, "--event")
                .ok_or_else(|| "template export needs --event <id> --out <file>".to_owned())?,
            out: flag_value(rest, "--out")
                .ok_or_else(|| "template export needs --event <id> --out <file>".to_owned())?,
            title: flag_value(rest, "--title"),
            id: flag_value(rest, "--id"),
        }),
        "list" => Ok(Command::List),
        "delete" => Ok(Command::Delete {
            template_id: positional(rest, 0, U_DELETE)?,
        }),
        "profile-import" => Ok(Command::ProfileImport {
            path: positional(rest, 0, U_PROFILE_IMPORT)?,
            params: collect_params(rest)?,
            dry_run,
            save,
            disabled,
        }),
        "profile-export" => Ok(Command::ProfileExport {
            out: flag_value(rest, "--out")
                .ok_or_else(|| "template profile-export needs --out <file>".to_owned())?,
            name: flag_value(rest, "--name"),
        }),
        other => Err(format!("unknown template verb `{other}`").into()),
    }
}

fn read_doc(path: &str) -> Result<Value, ClientError> {
    let meta = std::fs::metadata(path).map_err(|error| {
        ClientError::new("invalid_params", format!("could not read {path}: {error}"))
    })?;
    if meta.len() > MAX_TEMPLATE_FILE_BYTES {
        return Err(ClientError::new(
            "invalid_params",
            format!("{path} exceeds 256 KB"),
        ));
    }
    let text = std::fs::read_to_string(path).map_err(|error| {
        ClientError::new("invalid_params", format!("could not read {path}: {error}"))
    })?;
    serde_json::from_str(&text).map_err(|error| {
        ClientError::new(
            "invalid_params",
            format!("{path} is not valid JSON: {error}"),
        )
    })
}

fn invalid(message: String) -> ClientError {
    ClientError::new("invalid_params", message)
}

/// Action type ids the snapshot reports as usable, mirroring the web gallery.
fn available_action_types(snapshot: &Value) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    let types = snapshot.get("actionTypes").and_then(Value::as_array);
    let plugins = snapshot.get("plugins").and_then(Value::as_array);
    let enabled_plugins: BTreeSet<&str> = plugins
        .into_iter()
        .flatten()
        .filter(|plugin| {
            plugin.get("installed").and_then(Value::as_bool) == Some(true)
                && plugin.get("enabled").and_then(Value::as_bool) == Some(true)
        })
        .filter_map(|plugin| plugin.get("descriptor")?.get("id")?.as_str())
        .collect();
    for entry in types.into_iter().flatten() {
        let Some(id) = entry.get("id").and_then(Value::as_str) else {
            continue;
        };
        let source = entry.get("source");
        let kind = source
            .and_then(|source| source.get("kind"))
            .and_then(Value::as_str);
        match kind {
            Some("builtin") => {
                ids.insert(id.to_owned());
            }
            Some("plugin") => {
                let plugin_id = source
                    .and_then(|source| source.get("pluginId"))
                    .and_then(Value::as_str);
                if plugin_id.is_some_and(|plugin_id| enabled_plugins.contains(plugin_id)) {
                    ids.insert(id.to_owned());
                }
            }
            _ => {}
        }
    }
    ids
}

fn known_triggers(snapshot: &Value) -> BTreeSet<String> {
    let mut triggers: BTreeSet<String> = BUILTIN_TRIGGERS.iter().map(ToString::to_string).collect();
    if let Some(types) = snapshot.get("eventTypes").and_then(Value::as_array) {
        for entry in types {
            if let Some(name) = entry.get("type").and_then(Value::as_str) {
                triggers.insert(name.to_owned());
            }
        }
    }
    triggers
}

fn check_requirements(snapshot: &Value, templates: &[RuleTemplate]) -> Result<(), ClientError> {
    let available = available_action_types(snapshot);
    let triggers = known_triggers(snapshot);
    let mut problems = Vec::new();
    for template in templates {
        let (type_ids, trigger) = template_requirements(template);
        for id in type_ids {
            if !available.contains(&id) {
                problems.push(format!(
                    "template {} requires unavailable action type {id}",
                    template.id
                ));
            }
        }
        if !triggers.contains(&trigger) {
            problems.push(format!(
                "template {} has unknown trigger {trigger}",
                template.id
            ));
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(invalid(problems.join("; ")))
    }
}

struct GalleryTemplate {
    template: RuleTemplate,
    plugin_id: Option<String>,
}

fn gallery_plugin_id(template: &Value) -> Option<&str> {
    let source = template.get("source")?;
    if source.get("kind").and_then(Value::as_str) != Some("plugin") {
        return None;
    }
    source
        .get("pluginId")
        .and_then(Value::as_str)
        .or_else(|| template.get("pluginId").and_then(Value::as_str))
}

async fn read_gallery(client: &TikToolsClient) -> Result<Vec<GalleryTemplate>, ClientError> {
    client
        .automation_library_snapshot()
        .await?
        .catalog
        .templates
        .iter()
        .map(|raw| {
            let template = parse_rule_template(raw)
                .map_err(|e| invalid(format!("stored template gallery is corrupt: {e}")))?;
            Ok(GalleryTemplate {
                template,
                plugin_id: gallery_plugin_id(raw).map(str::to_owned),
            })
        })
        .collect()
}

fn apply_disabled(actions: &mut [Value], event: &mut Value) {
    for action in actions.iter_mut() {
        if let Some(object) = action.as_object_mut() {
            object.insert("enabled".to_owned(), Value::Bool(false));
        }
    }
    if let Some(object) = event.as_object_mut() {
        object.insert("enabled".to_owned(), Value::Bool(false));
    }
}

fn frozen_entry(mut actions: Vec<Value>, mut event: Value, disabled: bool) -> OwnerLibraryEntry {
    if disabled {
        apply_disabled(&mut actions, &mut event);
    }
    OwnerLibraryEntry { actions, event }
}

fn frozen_gallery(templates: &[RuleTemplate]) -> Result<Vec<Value>, ClientError> {
    let mut gallery: Vec<Value> = Vec::new();
    for template in templates {
        // A profile may instantiate one reusable template with several param
        // sets. Keep the former gallery upsert order without duplicate IDs.
        gallery
            .retain(|value| value.get("id").and_then(Value::as_str) != Some(template.id.as_str()));
        gallery.push(
            serde_json::to_value(template)
                .map_err(|e| invalid(format!("could not encode template: {e}")))?,
        );
    }
    Ok(gallery)
}

async fn submit_library(
    client: &TikToolsClient,
    snapshot: OwnerLibrarySnapshot,
    mutation: OwnerLibraryMutation,
) -> Result<OwnerLibraryAcknowledgement, ClientError> {
    let submission = client
        .automation_library_submit(OwnerLibrarySubmit {
            mutation,
            expected_revision: snapshot.revision,
            definition_digest: snapshot.definition_digest,
            host_id: snapshot.host_id,
            host_instance_id: snapshot.host_instance_id,
            provenance: None,
        })
        .await?;
    if let Some(acknowledgement) = submission.acknowledgement {
        return Ok(acknowledgement);
    }
    let rejected = submission
        .state
        .recent
        .first()
        .filter(|r| r.outcome == tiktools_client::automation_library::OwnerLibraryOutcome::Rejected)
        .and_then(|r| r.error_code.as_deref());
    let mut error = ClientError::new(
        rejected.unwrap_or("unconfirmed"),
        "The native library outcome requires review; inspect automation.library.get before another operation.",
    );
    error.data = Some(serde_json::json!({"state":submission.state}));
    Err(error)
}

fn expansion_error(_: TemplateInstantiationError) -> ClientError {
    ClientError::new(
        "too_large",
        "Template expansion exceeds its bounded import budget.",
    )
}

fn plan_value(
    template: &RuleTemplate,
    params: &Map<String, Value>,
    budget: &mut TemplateInstantiationBudget,
) -> Result<Value, ClientError> {
    let defaults = param_defaults(template.params.as_ref());
    let merged = merge_params(&[&defaults, params]);
    let instantiated = instantiate_template_bounded(template, &merged, None, &[], budget)
        .map_err(expansion_error)?;
    let (type_ids, trigger) = template_requirements(template);
    Ok(serde_json::json!({
        "template": template.id,
        "params": merged,
        "actions": instantiated.actions,
        "event": instantiated.event,
        "requirements": {"actionTypeIds": type_ids, "trigger": trigger},
    }))
}

pub async fn execute(client: &TikToolsClient, command: Command) -> Result<Value, ClientError> {
    match command {
        Command::Import {
            path,
            from_catalog,
            params,
            event_name,
            action_name,
            dry_run,
            save,
            disabled,
        } => {
            let request = ImportRequest {
                path,
                from_catalog,
                params,
                event_name,
                action_name,
                dry_run,
                save,
                disabled,
            };
            import_templates(client, request).await
        }
        Command::Export {
            event_id,
            out,
            title,
            id,
        } => export_template(client, event_id, out, title, id).await,
        Command::List => list_templates(client).await,
        Command::Delete { template_id } => delete_template(client, template_id).await,
        Command::ProfileImport {
            path,
            params,
            dry_run,
            save,
            disabled,
        } => import_profile(client, path, params, dry_run, save, disabled).await,
        Command::ProfileExport { out, name } => export_profile(client, out, name).await,
    }
}

/// The fields of `template import`, frozen from the parsed command line.
struct ImportRequest {
    path: String,
    from_catalog: Option<String>,
    params: Map<String, Value>,
    event_name: Option<String>,
    action_name: Option<String>,
    dry_run: bool,
    save: bool,
    disabled: bool,
}

async fn import_templates(
    client: &TikToolsClient,
    request: ImportRequest,
) -> Result<Value, ClientError> {
    let ImportRequest {
        path,
        from_catalog,
        params,
        event_name,
        action_name,
        dry_run,
        save,
        disabled,
    } = request;
    let templates;
    if let Some(catalog_id) = from_catalog.as_deref() {
        let gallery = read_gallery(client).await?;
        // Accept the bare template id or the plugin-qualified `plugin/id` form.
        let found = gallery.into_iter().find(|entry| {
            entry.template.id == catalog_id
                || entry.template.id.rsplit('/').next() == Some(catalog_id)
        });
        let Some(entry) = found else {
            return Err(invalid(format!(
                "no catalog template matches `{catalog_id}`; run `template list`"
            )));
        };
        templates = vec![entry.template];
    } else {
        let doc = read_doc(&path)?;
        if doc.get("profileVersion").is_some() {
            return Err(invalid(
                "this is a profile document; use `template profile-import`".to_owned(),
            ));
        }
        let (parsed, errors) = parse_rule_template_list(&doc);
        if !errors.is_empty() {
            return Err(invalid(errors.join("; ")));
        }
        templates = parsed;
    }
    if templates.is_empty() {
        return Err(invalid("no templates found".to_owned()));
    }
    if templates.len() > 1 && (event_name.is_some() || action_name.is_some()) {
        return Err(invalid(
            "--event-name/--action-name apply to single-template imports only".to_owned(),
        ));
    }
    let mut budget = TemplateInstantiationBudget::new();
    if dry_run {
        let plans: Vec<Value> = templates
            .iter()
            .map(|template| plan_value(template, &params, &mut budget))
            .collect::<Result<_, _>>()?;
        return result_value(serde_json::json!({"dryRun": true, "plans": plans}));
    }
    // Freeze source and generated IDs once before any host read.
    // One reviewed transaction stores the complete graph and gallery.
    let mut imported = Vec::with_capacity(templates.len());
    let mut entries = Vec::with_capacity(templates.len());
    for template in &templates {
        let defaults = param_defaults(template.params.as_ref());
        let merged = merge_params(&[&defaults, &params]);
        let action_names = action_name
            .clone()
            .map(|name| vec![name])
            .unwrap_or_default();
        let instantiated = instantiate_template_bounded(
            template,
            &merged,
            event_name.as_deref(),
            &action_names,
            &mut budget,
        )
        .map_err(expansion_error)?;
        let entry = frozen_entry(instantiated.actions, instantiated.event, disabled);
        imported.push(serde_json::json!({
            "template": template.id,
            "actions": entry.actions,
            "event": entry.event,
        }));
        entries.push(entry);
    }
    let gallery = save.then(|| frozen_gallery(&templates)).transpose()?;
    let snapshot = client.automation_library_snapshot().await?;
    check_requirements(&snapshot.definitions, &templates)?;
    let first = entries.remove(0);
    let mutation = OwnerLibraryMutation::ApplyTemplate {
        entry: first,
        profile_id: snapshot.catalog.active_id.clone(),
        additional_entries: (!entries.is_empty()).then_some(entries),
        templates: gallery,
    };
    let acknowledgement = submit_library(client, snapshot, mutation).await?;
    result_value(
        serde_json::json!({"imported": imported, "savedToGallery": save,"acknowledgement":acknowledgement}),
    )
}

async fn export_template(
    client: &TikToolsClient,
    event_id: String,
    out: String,
    title: Option<String>,
    id: Option<String>,
) -> Result<Value, ClientError> {
    let snapshot = client.automation_snapshot().await?;
    let events = snapshot
        .get("events")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let event = events
        .iter()
        .find(|entry| entry.get("id").and_then(Value::as_str) == Some(event_id.as_str()))
        .ok_or_else(|| invalid(format!("event {event_id} not found")))?;
    let actions = snapshot
        .get("actions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let action_ids: Vec<&str> = event
        .get("actionIds")
        .and_then(Value::as_array)
        .map(|ids| ids.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let mut exported = Vec::new();
    for action_id in &action_ids {
        let action = actions
            .iter()
            .find(|entry| entry.get("id").and_then(Value::as_str) == Some(*action_id))
            .ok_or_else(|| invalid(format!("action {action_id} not found")))?;
        exported.push(serde_json::json!({
            "name": action.get("name"),
            "typeId": action.get("typeId"),
            "enabled": action.get("enabled"),
            "config": action.get("config").cloned().unwrap_or(Value::Object(Map::new())),
        }));
    }
    if exported.is_empty() {
        return Err(invalid(format!(
            "event {event_id} has no actions to export"
        )));
    }
    let doc = serde_json::json!({
        "templateVersion": 1,
        "id": id.unwrap_or_else(|| format!("export-{event_id}")),
        "title": title.or_else(|| event.get("name").and_then(Value::as_str).map(str::to_owned)).unwrap_or_else(|| "Exported template".to_owned()),
        "description": "",
        "icon": "plugin",
        "actions": exported,
        "event": {
            "name": event.get("name"),
            "enabled": event.get("enabled"),
            "trigger": event.get("trigger"),
            "filters": event.get("filters").cloned().unwrap_or(Value::Array(Vec::new())),
            "cooldownMs": event.get("cooldownMs"),
            "cooldownScope": event.get("cooldownScope"),
            "runMode": event.get("runMode"),
        },
    });
    let parsed = parse_rule_template(&doc).map_err(|errors| invalid(errors.to_string()))?;
    std::fs::write(
        &out,
        serde_json::to_string_pretty(&parsed).unwrap_or_default(),
    )
    .map_err(|error| invalid(format!("could not write {out}: {error}")))?;
    result_value(serde_json::json!({"path": out, "template": parsed.id}))
}

async fn list_templates(client: &TikToolsClient) -> Result<Value, ClientError> {
    let gallery = read_gallery(client).await?;
    let templates: Vec<Value> = gallery
        .iter()
        .map(|entry| {
            let mut row = serde_json::json!({
                "id": entry.template.id,
                "title": entry.template.title.default,
                "trigger": entry.template.event.trigger,
                "actions": entry.template.actions.len(),
                "custom": entry.plugin_id.is_none(),
            });
            if let Some(plugin_id) = &entry.plugin_id {
                row["pluginId"] = serde_json::json!(plugin_id);
            }
            row
        })
        .collect();
    result_value(serde_json::json!({"templates": templates}))
}

async fn delete_template(
    client: &TikToolsClient,
    template_id: String,
) -> Result<Value, ClientError> {
    let snapshot = client.automation_library_snapshot().await?;
    let Some(existing) = snapshot
        .catalog
        .templates
        .iter()
        .find(|entry| entry.get("id").and_then(Value::as_str) == Some(template_id.as_str()))
    else {
        return Err(invalid(format!("template {template_id} not in gallery")));
    };
    if let Some(plugin_id) = gallery_plugin_id(existing) {
        return Err(invalid(format!(
            "template {template_id} belongs to plugin {plugin_id}; uninstall the plugin to remove it"
        )));
    }
    let acknowledgement = submit_library(
        client,
        snapshot,
        OwnerLibraryMutation::DeleteTemplate {
            id: template_id.clone(),
        },
    )
    .await?;
    result_value(serde_json::json!({"deleted": template_id,"acknowledgement":acknowledgement}))
}

async fn import_profile(
    client: &TikToolsClient,
    path: String,
    params: Map<String, Value>,
    dry_run: bool,
    save: bool,
    disabled: bool,
) -> Result<Value, ClientError> {
    let doc = read_doc(&path)?;
    if doc.get("templateVersion").is_some() {
        return Err(invalid(
            "this is a template document; use `template import`".to_owned(),
        ));
    }
    let profile = parse_profile(&doc).map_err(|errors| invalid(errors.to_string()))?;
    let templates: Vec<RuleTemplate> = profile
        .entries
        .iter()
        .map(|entry| entry.template.clone())
        .collect();
    let mut budget = TemplateInstantiationBudget::new();
    if dry_run {
        let plans: Vec<Value> = profile
            .entries
            .iter()
            .map(|entry| -> Result<Value, ClientError> {
                let defaults = param_defaults(entry.template.params.as_ref());
                let merged = merge_params(&[&defaults, &profile.params, &entry.params, &params]);
                let instantiated =
                    instantiate_template_bounded(&entry.template, &merged, None, &[], &mut budget)
                        .map_err(expansion_error)?;
                let (type_ids, trigger) = template_requirements(&entry.template);
                Ok(serde_json::json!({
                    "template": entry.template.id,
                    "params": merged,
                    "actions": instantiated.actions,
                    "event": instantiated.event,
                    "requirements": {"actionTypeIds": type_ids, "trigger": trigger},
                }))
            })
            .collect::<Result<_, _>>()?;
        return result_value(
            serde_json::json!({"dryRun": true, "profile": profile.id, "plans": plans}),
        );
    }
    let mut imported = Vec::with_capacity(profile.entries.len());
    let mut entries = Vec::with_capacity(profile.entries.len());
    for entry in &profile.entries {
        let defaults = param_defaults(entry.template.params.as_ref());
        let merged = merge_params(&[&defaults, &profile.params, &entry.params, &params]);
        let instantiated =
            instantiate_template_bounded(&entry.template, &merged, None, &[], &mut budget)
                .map_err(expansion_error)?;
        let frozen = frozen_entry(instantiated.actions, instantiated.event, disabled);
        imported.push(serde_json::json!({
            "template": entry.template.id,
            "actions": frozen.actions,
            "event": frozen.event,
        }));
        entries.push(frozen);
    }
    let gallery = save.then(|| frozen_gallery(&templates)).transpose()?;
    let snapshot = client.automation_library_snapshot().await?;
    check_requirements(&snapshot.definitions, &templates)?;
    let mutation = OwnerLibraryMutation::ImportProfile {
        profile: OwnerLibraryProfile {
            id: profile.id.clone(),
            name: profile.name,
            description: profile.description,
        },
        entries,
        templates: gallery,
    };
    let acknowledgement = submit_library(client, snapshot, mutation).await?;
    result_value(
        serde_json::json!({"profile": profile.id, "imported": imported, "savedToGallery": save,"acknowledgement":acknowledgement}),
    )
}

async fn export_profile(
    client: &TikToolsClient,
    out: String,
    name: Option<String>,
) -> Result<Value, ClientError> {
    let snapshot = client.automation_snapshot().await?;
    let events = snapshot
        .get("events")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let actions = snapshot
        .get("actions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut entries = Vec::new();
    let mut skipped = 0u64;
    let mut skipped_events = Vec::new();
    for event in &events {
        let Some(event_id) = event.get("id").and_then(Value::as_str) else {
            continue;
        };
        let action_ids: Vec<&str> = event
            .get("actionIds")
            .and_then(Value::as_array)
            .map(|ids| ids.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let mut exported = Vec::new();
        for action_id in &action_ids {
            if let Some(action) = actions
                .iter()
                .find(|entry| entry.get("id").and_then(Value::as_str) == Some(*action_id))
            {
                exported.push(serde_json::json!({
                    "name": action.get("name"),
                    "typeId": action.get("typeId"),
                    "enabled": action.get("enabled"),
                    "config": action.get("config").cloned().unwrap_or(Value::Object(Map::new())),
                }));
            }
        }
        if exported.is_empty() {
            skipped += 1;
            // An event whose actions cannot be resolved does not fit the
            // profile shape (templates need at least one action), so it
            // would be lost on restore. Name it instead of dropping it
            // silently: the operator needs to know this export is not a
            // complete backup.
            if skipped_events.len() < 50 {
                skipped_events.push(serde_json::json!({
                    "id": event_id,
                    "name": event.get("name").and_then(Value::as_str).unwrap_or_default(),
                    "reason": "no resolvable actions",
                }));
            }
            continue;
        }
        entries.push(serde_json::json!({
            "template": {
                "templateVersion": 1,
                "id": format!("export-{event_id}"),
                "title": event.get("name"),
                "description": "",
                "icon": "plugin",
                "actions": exported,
                "event": {
                    "name": event.get("name"),
                    "enabled": event.get("enabled"),
                    "trigger": event.get("trigger"),
                    "filters": event.get("filters").cloned().unwrap_or(Value::Array(Vec::new())),
                    "cooldownMs": event.get("cooldownMs"),
                    "cooldownScope": event.get("cooldownScope"),
                    "runMode": event.get("runMode"),
                },
            },
            "params": {},
        }));
    }
    let doc = serde_json::json!({
        "profileVersion": 1,
        "id": "exported-profile",
        "name": name.unwrap_or_else(|| "Exported profile".to_owned()),
        "description": "",
        "params": {},
        "templates": entries,
    });
    parse_profile(&doc).map_err(|errors| invalid(errors.to_string()))?;
    std::fs::write(&out, serde_json::to_string_pretty(&doc).unwrap_or_default())
        .map_err(|error| invalid(format!("could not write {out}: {error}")))?;
    result_value(serde_json::json!({
        "path": out,
        "entries": entries.len(),
        "skipped": skipped,
        "skippedEvents": skipped_events,
    }))
}

#[cfg(test)]
mod tests {
    use super::Command;
    use super::parse;

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn import_parses_params_and_flags() {
        // `CommandError` has no Debug (it prints usage instead), so match
        // rather than unwrap.
        let parsed = parse(&args(&[
            "import",
            "rules.json",
            "--param",
            "port=8080",
            "--param",
            "host=127.0.0.1",
            "--dry-run",
            "--no-save",
        ]));
        assert!(matches!(
            parsed,
            Ok(Command::Import { path, params, dry_run: true, save: false, .. })
                if path == "rules.json"
                    && params.get("port") == Some(&serde_json::json!(8080))
                    && params.get("host") == Some(&serde_json::json!("127.0.0.1"))
        ));
    }

    #[test]
    fn import_rejects_malformed_params_and_missing_file() {
        assert!(parse(&args(&["import", "rules.json", "--param", "nope"])).is_err());
        assert!(parse(&args(&["import"])).is_err());
    }

    #[test]
    fn export_requires_event_and_out() {
        assert!(matches!(
            parse(&args(&["export", "--event", "e1", "--out", "t.json"])),
            Ok(Command::Export { .. })
        ));
        assert!(parse(&args(&["export", "--event", "e1"])).is_err());
    }

    #[test]
    fn profile_verbs_parse() {
        assert!(matches!(
            parse(&args(&["profile-import", "p.json"])),
            Ok(Command::ProfileImport { .. })
        ));
        assert!(matches!(
            parse(&args(&["profile-export", "--out", "p.json"])),
            Ok(Command::ProfileExport { .. })
        ));
        assert!(parse(&args(&["profile-export"])).is_err());
        assert!(parse(&args(&["nope"])).is_err());
    }
}
