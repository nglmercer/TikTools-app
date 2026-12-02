//! Cloud sync for the automation library, record by record.
//!
//! Every action and event is one record with its own digest. A sync pass compares
//! the local library, the Cloud snapshot and the digests stored at the last sync:
//!
//! - a record changed on one side only takes that side's version;
//! - a record changed on both sides with different content is a conflict: the UI
//!   version wins when this host runs as the UI, the remote version otherwise;
//! - records the other side did not touch are kept, so one side's change never
//!   erases an unrelated change made on the other side.
//!
//! The local half of the merged library commits as one fenced automation-database
//! transaction. The merged snapshot is then published as one Cloud record. The
//! sync base (digests, revision, cursor) lives in the automation database and is
//! advanced afterwards only while the exact local write fence still holds; a
//! lagging base is safe, while a base written ahead of an uncertain publication
//! can make the next merge roll back valid local state.
//!
//! [`LIBRARY_SYNC_BASE_KEY`] is retained only as the legacy migration source.
//!
//! The merge is a pure function tested without I/O. Only
//! [`AppCore::automation_library_sync_now`] performs I/O.
//!

#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
use super::owner_library::{
    library_profile_id, owner_library_digest, OwnerLibraryCatalog, OwnerLibraryPack,
};
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
use super::AutomationKind;
use super::OperationError;
use crate::AppCore;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
use std::collections::BTreeSet;
use tiktools_plugin_api::sync::recover_mutex;

/// Legacy PointsDB app-state key migrated into the automation database.
pub const LIBRARY_SYNC_BASE_KEY: &str = "sync.automationLibrary.base";
/// Domain event emitted after a library change has been synced.
pub const AUTOMATION_LIBRARY_CHANGED_EVENT: &str = "automation-library-changed";

/// How a sync pass moved the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LibrarySyncAction {
    /// Nothing changed on either side.
    Nothing,
    /// Local changes were published; nothing came from the Cloud.
    PushLocal,
    /// Cloud changes were written locally (possibly with local changes published too).
    ApplyRemote,
    /// Conflicting records were resolved in favour of the UI version.
    PushLocalWinsConflict,
    /// Conflicting records were resolved in favour of the Cloud version; the local edit was discarded.
    ApplyRemoteWinsConflict,
}

/// Value returned by one sync pass.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySyncResult {
    pub action: LibrarySyncAction,
    pub revision: String,
    pub conflicts: usize,
    /// Why the pass was refused, when it was. Nothing is written or published in that
    /// case, and the sync base does not advance, so the next pass tries again.
    pub rejection: Option<String>,
}

/// Durable sync base: the state both sides agreed on at the last sync.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LibrarySyncBase {
    /// Local write counter of the automation library when this base was taken. A
    /// match with the current counter and the Cloud token skips the merge entirely.
    #[serde(default)]
    pub local_version: Option<i64>,
    /// Cloud record token the base was taken from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// Cloud cursor used to read subsequent changes.
    #[serde(default)]
    pub cursor: i64,
    /// Digest of every merge item as both sides held it at the last sync, keyed
    /// `action:<id>`, `event:<id>`, `profile:<id>`, `template:<id>` or `active`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub records: BTreeMap<String, String>,
    /// Content of every profile at the last sync. A three-way merge of profile
    /// membership needs what each side started from, not only its digest.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub profiles: BTreeMap<String, Value>,
}

/// Feature-independent view of the Cloud library record.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LibrarySyncRecord {
    #[serde(default)]
    pub schema_version: u32,
    pub origin: String,
    pub revision: String,
    pub snapshot: Value,
}

#[cfg(feature = "cloud-auth")]
impl From<cloud_client::LibraryRecord> for LibrarySyncRecord {
    fn from(record: cloud_client::LibraryRecord) -> Self {
        Self {
            schema_version: record.schema_version,
            origin: record.origin,
            revision: record.revision,
            snapshot: record.snapshot,
        }
    }
}

#[cfg(all(feature = "cloud-auth", feature = "persistence"))]
fn cloud_error(error: cloud_client::SyncError) -> OperationError {
    use cloud_client::SyncError;
    let message = error.to_string();
    match error {
        SyncError::Configuration | SyncError::Protocol => OperationError::invalid(message),
        SyncError::Unauthorized | SyncError::WrongAccount => OperationError::unavailable(message),
        SyncError::Conflict | SyncError::CursorExpired => OperationError::conflict(message),
        SyncError::RateLimited { .. } | SyncError::TooManyPages => OperationError::timeout(message),
        _ => OperationError::unavailable(message),
    }
}

/// Record key shared by the base, the merge and the published snapshot.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn record_key(kind: AutomationKind, id: &str) -> String {
    let family = match kind {
        AutomationKind::Action => "action",
        AutomationKind::Event => "event",
    };
    format!("{family}:{id}")
}

/// Splits a record key back into its kind and id.
#[cfg(all(feature = "cloud-auth", feature = "persistence"))]
fn split_key(key: &str) -> Option<(AutomationKind, &str)> {
    if let Some(id) = key.strip_prefix("action:") {
        Some((AutomationKind::Action, id))
    } else {
        key.strip_prefix("event:")
            .map(|id| (AutomationKind::Event, id))
    }
}

/// Records of a library definitions object, keyed by [`record_key`]. The
/// definitions must list both actions and events; anything else is refused,
/// because reading a malformed snapshot as empty would delete local records.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn record_map(definitions: &Value) -> Result<BTreeMap<String, Value>, OperationError> {
    let mut records = BTreeMap::new();
    for (kind, list) in [
        (AutomationKind::Action, "actions"),
        (AutomationKind::Event, "events"),
    ] {
        let items = definitions
            .get(list)
            .and_then(Value::as_array)
            .ok_or_else(|| {
                OperationError::invalid("library definitions must list actions and events")
            })?;
        for item in items {
            let id = item
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| !id.is_empty())
                .ok_or_else(|| OperationError::invalid("library record has no id"))?;
            if records.insert(record_key(kind, id), item.clone()).is_some() {
                return Err(OperationError::invalid(
                    "library contains a duplicate record id",
                ));
            }
        }
    }
    Ok(records)
}

/// Remote records of a Cloud snapshot.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn remote_records(snapshot: &Value) -> Result<BTreeMap<String, Value>, OperationError> {
    let definitions = snapshot.get("definitions").ok_or_else(|| {
        OperationError::invalid("remote automation library snapshot has no definitions")
    })?;
    record_map(definitions)
}

/// Base key of the active profile id. Profiles are `profile:<id>`, templates `template:<id>`.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
const ACTIVE_KEY: &str = "active";

/// Whether a merge key is an automation record (an action or an event).
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn is_record_key(key: &str) -> bool {
    key.starts_with("action:") || key.starts_with("event:")
}

/// Catalog part of a sync: profiles, templates and the active profile id.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn is_catalog_key(key: &str) -> bool {
    !is_record_key(key)
}

/// Catalog state keyed for the merge: one entry per profile and template, and the active id.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn catalog_map(catalog: &OwnerLibraryCatalog) -> Result<BTreeMap<String, Value>, OperationError> {
    let mut map = BTreeMap::new();
    for pack in &catalog.packs {
        let value = serde_json::to_value(pack)
            .map_err(|_| OperationError::internal("automation library profile is unavailable"))?;
        if map.insert(format!("profile:{}", pack.id), value).is_some() {
            return Err(OperationError::invalid(
                "catalog contains a duplicate profile id",
            ));
        }
    }
    for template in &catalog.templates {
        let id = template
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .ok_or_else(|| OperationError::invalid("catalog template has no id"))?;
        if map
            .insert(format!("template:{id}"), template.clone())
            .is_some()
        {
            return Err(OperationError::invalid(
                "catalog contains a duplicate template id",
            ));
        }
    }
    map.insert(
        ACTIVE_KEY.to_owned(),
        Value::String(catalog.active_id.clone()),
    );
    Ok(map)
}

/// The merged catalog back in its own shape. A profile that the merge removed while the
/// active id still points at it falls back to the default profile.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn merged_catalog(merged: &BTreeMap<String, Value>) -> Result<OwnerLibraryCatalog, OperationError> {
    let mut packs = Vec::new();
    let mut templates = Vec::new();
    let mut active = "default".to_owned();
    for (key, value) in merged {
        if key.starts_with("profile:") {
            packs.push(
                serde_json::from_value::<OwnerLibraryPack>(value.clone())
                    .map_err(|_| OperationError::invalid("library profile is malformed"))?,
            );
        } else if key.starts_with("template:") {
            templates.push(value.clone());
        } else if key == ACTIVE_KEY {
            active = value
                .as_str()
                .ok_or_else(|| OperationError::invalid("active library profile is malformed"))?
                .to_owned();
        }
    }
    if active != "default" && !packs.iter().any(|pack| pack.id == active) {
        active = "default".to_owned();
    }
    Ok(OwnerLibraryCatalog {
        packs,
        active_id: active,
        templates,
    })
}

/// Catalog of a Cloud snapshot, keyed for the merge. A snapshot without a catalog is refused.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn remote_catalog_map(snapshot: &Value) -> Result<BTreeMap<String, Value>, OperationError> {
    let catalog = snapshot.get("catalog").ok_or_else(|| {
        OperationError::invalid("remote automation library snapshot has no catalog")
    })?;
    let catalog: OwnerLibraryCatalog = serde_json::from_value(catalog.clone())
        .map_err(|_| OperationError::invalid("remote automation library catalog is malformed"))?;
    catalog_map(&catalog)
}

/// Stable format marker of the profile-scoped automation-library snapshot.
/// The marker is inside the one atomic Cloud record: profile documents are
/// logical sections of that record, so a migration cannot expose half-written
/// ownership state the way independently written record keys could.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
const LIBRARY_SYNC_V2_FORMAT: &str = "automation-library-sync/v2";

#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn invalid_remote(message: &str) -> OperationError {
    OperationError::invalid(format!(
        "remote automation library snapshot is invalid: {message}"
    ))
}

#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn exact_object<'a>(
    value: &'a Value,
    keys: &[&str],
    what: &str,
) -> Result<&'a serde_json::Map<String, Value>, OperationError> {
    let object = value
        .as_object()
        .ok_or_else(|| invalid_remote(&format!("{what} must be an object")))?;
    if object.keys().any(|key| !keys.contains(&key.as_str())) {
        return Err(invalid_remote(&format!("{what} has an unexpected shape")));
    }
    Ok(object)
}

#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn text_field<'a>(
    object: &'a serde_json::Map<String, Value>,
    key: &str,
    what: &str,
) -> Result<&'a str, OperationError> {
    object
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| invalid_remote(&format!("{what} is missing")))
}

#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn validate_v2_migration(value: Option<&Value>) -> Result<(), OperationError> {
    let Some(value) = value else {
        return Ok(());
    };
    let migration = exact_object(
        value,
        &[
            "fromSchemaVersion",
            "sourceRevision",
            "sourceToken",
            "migratedByHostId",
        ],
        "migration",
    )?;
    if migration.get("fromSchemaVersion").and_then(Value::as_u64) != Some(1) {
        return Err(invalid_remote("migration must come from schema version 1"));
    }
    for key in ["sourceRevision", "sourceToken", "migratedByHostId"] {
        if !migration.get(key).is_some_and(Value::is_string) {
            return Err(invalid_remote("migration metadata is malformed"));
        }
    }
    Ok(())
}

/// Migration metadata carried forward in every v2 publication. A v1 source is
/// migrated once and marked with the Cloud/server revisions that identified it;
/// an existing v2 marker is preserved unchanged.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn publication_migration(
    remote: Option<&LibrarySyncRecord>,
    server_token: Option<&str>,
    host_id: &str,
) -> Option<Value> {
    let remote = remote?;
    if remote.schema_version == 2 {
        return remote.snapshot.get("migration").cloned();
    }
    if remote.schema_version == 1 {
        return Some(serde_json::json!({
            "fromSchemaVersion": 1,
            "sourceRevision": remote.revision,
            "sourceToken": server_token.unwrap_or(""),
            "migratedByHostId": host_id,
        }));
    }
    None
}

/// Reads the profile-scoped v2 snapshot back into the flat merge keyspace.
/// Ownership is explicit and exclusive: every record appears inside exactly
/// one profile section, records outside custom sections belong to `default`,
/// and duplicate placement is malformed rather than a merge conflict.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn remote_state_v2(snapshot: &Value) -> Result<BTreeMap<String, Value>, OperationError> {
    let root = exact_object(
        snapshot,
        &[
            "format",
            "hostId",
            "hostInstanceId",
            "revision",
            "manifest",
            "profiles",
            "templates",
            "migration",
        ],
        "v2 snapshot",
    )?;
    if root.get("format").and_then(Value::as_str) != Some(LIBRARY_SYNC_V2_FORMAT) {
        return Err(invalid_remote("unsupported format marker"));
    }
    for key in ["hostId", "hostInstanceId", "revision"] {
        text_field(root, key, key)?;
    }
    validate_v2_migration(root.get("migration"))?;
    let manifest_value = root
        .get("manifest")
        .ok_or_else(|| invalid_remote("manifest is missing"))?;
    let manifest = exact_object(
        manifest_value,
        &["activeProfile", "profiles", "templates"],
        "manifest",
    )?;
    let active = text_field(manifest, "activeProfile", "active profile")?;
    if !library_profile_id(active) {
        return Err(invalid_remote("active profile id is invalid"));
    }
    let metadata = manifest
        .get("profiles")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid_remote("manifest profiles must be a list"))?;
    let manifest_templates = manifest
        .get("templates")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid_remote("manifest templates must be a list"))?;
    let sections = root
        .get("profiles")
        .and_then(Value::as_object)
        .ok_or_else(|| invalid_remote("profiles must be an object"))?;
    if !sections.contains_key("default") {
        return Err(invalid_remote("the default profile section is missing"));
    }

    let mut meta_by_id = BTreeMap::new();
    for item in metadata {
        let item = exact_object(item, &["id", "name", "description"], "profile metadata")?;
        let id = text_field(item, "id", "profile id")?;
        if id == "default" || !library_profile_id(id) {
            return Err(invalid_remote("profile id is invalid"));
        }
        let name = text_field(item, "name", "profile name")?;
        let description = item
            .get("description")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid_remote("profile description is missing"))?;
        if meta_by_id
            .insert(id.to_owned(), (name.to_owned(), description.to_owned()))
            .is_some()
        {
            return Err(invalid_remote("duplicate profile id in manifest"));
        }
    }
    for id in sections.keys() {
        if id != "default" && !meta_by_id.contains_key(id) {
            return Err(invalid_remote(
                "profile section is missing manifest metadata",
            ));
        }
        if !library_profile_id(id) {
            return Err(invalid_remote("profile section id is invalid"));
        }
    }
    for id in meta_by_id.keys() {
        if !sections.contains_key(id) {
            return Err(invalid_remote("manifest profile is missing its section"));
        }
    }

    let templates_value = root
        .get("templates")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid_remote("templates must be a list"))?;
    let mut template_ids = BTreeSet::new();
    for template in templates_value {
        let id = template
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .ok_or_else(|| invalid_remote("template has no id"))?;
        if !template_ids.insert(id.to_owned()) {
            return Err(invalid_remote("duplicate template id"));
        }
    }
    let manifest_template_ids: BTreeSet<String> = manifest_templates
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| invalid_remote("manifest template id is malformed"))
        })
        .collect::<Result<_, _>>()?;
    if manifest_template_ids.len() != manifest_templates.len() {
        return Err(invalid_remote("duplicate template id in manifest"));
    }
    if template_ids != manifest_template_ids {
        return Err(invalid_remote(
            "manifest templates do not match the template documents",
        ));
    }

    let mut all_actions = Vec::new();
    let mut all_events = Vec::new();
    let mut packs = Vec::new();
    for (profile_id, section) in sections {
        let section = exact_object(section, &["actions", "events"], "profile section")?;
        let mut action_ids = Vec::new();
        let mut event_ids = Vec::new();
        for (list, ids, target) in [
            ("actions", &mut action_ids, &mut all_actions),
            ("events", &mut event_ids, &mut all_events),
        ] {
            let records = section
                .get(list)
                .and_then(Value::as_array)
                .ok_or_else(|| invalid_remote("profile records must be lists"))?;
            for record in records {
                let id = record
                    .get("id")
                    .and_then(Value::as_str)
                    .filter(|id| !id.is_empty())
                    .ok_or_else(|| invalid_remote("library record has no id"))?;
                ids.push(id.to_owned());
                target.push(record.clone());
            }
        }
        if profile_id != "default" {
            let (name, description) = meta_by_id
                .get(profile_id)
                .ok_or_else(|| invalid_remote("profile metadata is missing"))?;
            packs.push(OwnerLibraryPack {
                id: profile_id.clone(),
                name: name.clone(),
                description: description.clone(),
                event_ids,
                action_ids,
            });
        }
    }
    if active != "default" && !packs.iter().any(|pack| pack.id == active) {
        return Err(invalid_remote("active profile does not exist"));
    }
    let definitions = serde_json::json!({"actions": all_actions, "events": all_events});
    let mut state = record_map(&definitions)?;
    let catalog = OwnerLibraryCatalog {
        packs,
        active_id: active.to_owned(),
        templates: templates_value.clone(),
    };
    state.extend(catalog_map(&catalog)?);
    Ok(state)
}

/// Everything a Cloud snapshot contributes to the merge: records and catalog.
/// A missing format marker is the legacy global v1 shape; a present marker
/// must be the supported profile-scoped v2 shape.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn remote_state(snapshot: &Value) -> Result<BTreeMap<String, Value>, OperationError> {
    match snapshot.get("format") {
        Some(Value::String(format)) if format == LIBRARY_SYNC_V2_FORMAT => {
            remote_state_v2(snapshot)
        }
        Some(_) => Err(invalid_remote("unsupported format marker")),
        None => {
            let mut state = remote_records(snapshot)?;
            state.extend(remote_catalog_map(snapshot)?);
            Ok(state)
        }
    }
}

/// Validates that the transport envelope schema and the snapshot format agree,
/// then reads the snapshot into the merge keyspace.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn remote_record_state(
    record: &LibrarySyncRecord,
) -> Result<BTreeMap<String, Value>, OperationError> {
    let snapshot_is_v2 =
        record.snapshot.get("format").and_then(Value::as_str) == Some(LIBRARY_SYNC_V2_FORMAT);
    if (record.schema_version == 2) != snapshot_is_v2 {
        return Err(invalid_remote("schema version and snapshot format differ"));
    }
    remote_state(&record.snapshot)
}

/// The outcome of merging the two sides against the base, decided without I/O.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
#[derive(Debug, Default, PartialEq, Eq)]
struct LibraryMerge {
    /// The merged state of every record that survives. Removed records are absent.
    merged: BTreeMap<String, Value>,
    /// Records whose local state must change: `Some` to create or update, `None` to remove.
    local_changes: BTreeMap<String, Option<Value>>,
    /// Whether the merged library differs from the Cloud record and must be published.
    publish: bool,
    /// Records changed on both sides with different content.
    conflicts: usize,
}

/// Merges one profile changed on both sides. Name and description are scalars: a side
/// that did not change them takes the other side's value, and two different changes
/// are a conflict (the UI wins on the UI). Membership lists are merged as sets against
/// the base, so each side's additions survive and each side's removals apply. Returns
/// the merged profile and the number of scalar conflicts.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn merge_profile(
    base: Option<&Value>,
    local: &Value,
    remote: &Value,
    this_is_ui: bool,
) -> (Value, usize) {
    let mut conflicts = 0;
    let mut out = local.clone();
    let Some(object) = out.as_object_mut() else {
        return (local.clone(), 0);
    };
    for field in ["name", "description"] {
        let (b, l, r) = (
            base.and_then(|v| v.get(field)),
            local.get(field),
            remote.get(field),
        );
        let value = if l == r {
            l
        } else if l == b {
            r
        } else if r == b {
            l
        } else {
            conflicts += 1;
            if this_is_ui {
                l
            } else {
                r
            }
        };
        object.insert(field.to_owned(), value.cloned().unwrap_or(Value::Null));
    }
    for field in ["eventIds", "actionIds"] {
        let ids = |v: Option<&Value>| -> Vec<String> {
            v.and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|id| id.as_str().map(str::to_owned))
                .collect()
        };
        let merged = merge_id_sets(
            &ids(base.and_then(|v| v.get(field))),
            &ids(local.get(field)),
            &ids(remote.get(field)),
        );
        object.insert(
            field.to_owned(),
            Value::Array(merged.into_iter().map(Value::String).collect()),
        );
    }
    (out, conflicts)
}

/// Three-way merge of a membership list. An id one side removed is gone; an id one
/// side added is kept; the local order comes first, then ids only the remote added.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn merge_id_sets(base: &[String], local: &[String], remote: &[String]) -> Vec<String> {
    let base: BTreeSet<&str> = base.iter().map(String::as_str).collect();
    let local_set: BTreeSet<&str> = local.iter().map(String::as_str).collect();
    let remote_set: BTreeSet<&str> = remote.iter().map(String::as_str).collect();
    let removed = |side: &BTreeSet<&str>| -> BTreeSet<&str> {
        base.iter()
            .copied()
            .filter(|id| !side.contains(id))
            .collect()
    };
    let mut gone = removed(&local_set);
    gone.extend(removed(&remote_set));
    let mut out: Vec<String> = Vec::new();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for id in local {
        if !gone.contains(id.as_str()) && seen.insert(id.as_str()) {
            out.push(id.clone());
        }
    }
    for id in remote {
        let remote_added = !base.contains(id.as_str()) && !local_set.contains(id.as_str());
        if remote_added && !gone.contains(id.as_str()) && seen.insert(id.as_str()) {
            out.push(id.clone());
        }
    }
    out
}

/// Profile that owns one record in a merge keyspace, or `default` when no
/// custom profile lists it. Malformed/non-array membership fields simply do
/// not claim the record; catalog validation remains the authoritative shape
/// check before anything is written.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn owner_in_profile_items<'a>(
    items: impl IntoIterator<Item = (&'a String, &'a Value)>,
    field: &str,
    id: &str,
) -> String {
    items
        .into_iter()
        .find_map(|(key, profile)| {
            if !key.starts_with("profile:") {
                return None;
            }
            let claimed = profile
                .get(field)
                .and_then(Value::as_array)
                .is_some_and(|ids| ids.iter().any(|member| member.as_str() == Some(id)));
            claimed.then(|| key.trim_start_matches("profile:").to_owned())
        })
        .unwrap_or_else(|| "default".to_owned())
}

#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn owner_in_merge_items(map: &BTreeMap<String, Value>, record_kind: &str, id: &str) -> String {
    let field = if record_kind == "action" {
        "actionIds"
    } else {
        "eventIds"
    };
    owner_in_profile_items(map.iter(), field, id)
}

/// Reconciles the one cross-key invariant that record-by-record merging cannot
/// represent: ownership of a record is one scalar value, not independent
/// membership booleans on every profile. This matters especially for transfers
/// to `default`, because default ownership is represented by the absence of a
/// custom membership and therefore never produces a duplicate claimant.
///
/// A side that does not have the record abstains: deleting a record is not a
/// transfer to default. When both sides have it, ownership is merged as a
/// three-way scalar; if both sides changed it differently, the same UI/Cloud
/// rule used for record conflicts chooses the winner. The losing profile
/// memberships are then stripped so catalog validation never sees duplicate
/// ownership. Returns the number of true transfer conflicts.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn reconcile_unique_record_ownership(
    merged: &mut BTreeMap<String, Value>,
    base: &BTreeMap<String, String>,
    base_profiles: &BTreeMap<String, Value>,
    local: &BTreeMap<String, Value>,
    remote: &BTreeMap<String, Value>,
    this_is_ui: bool,
) -> usize {
    let record_keys: Vec<(String, String)> = merged
        .keys()
        .filter_map(|key| {
            key.split_once(':')
                .filter(|(kind, _)| *kind == "action" || *kind == "event")
                .map(|(kind, id)| (kind.to_owned(), id.to_owned()))
        })
        .collect();
    let mut conflicts = 0;
    for (kind, id) in record_keys {
        let field = if kind == "action" {
            "actionIds"
        } else {
            "eventIds"
        };
        let record_key = format!("{kind}:{id}");
        let base_owner = base
            .contains_key(&record_key)
            .then(|| owner_in_profile_items(base_profiles.iter(), field, &id));
        let local_owner = local
            .contains_key(&record_key)
            .then(|| owner_in_merge_items(local, &kind, &id));
        let remote_owner = remote
            .contains_key(&record_key)
            .then(|| owner_in_merge_items(remote, &kind, &id));
        let mut chosen = match (local_owner, remote_owner) {
            (Some(local_owner), Some(remote_owner)) => {
                if local_owner == remote_owner {
                    local_owner
                } else if Some(&local_owner) == base_owner.as_ref() {
                    remote_owner
                } else if Some(&remote_owner) == base_owner.as_ref() {
                    local_owner
                } else {
                    conflicts += 1;
                    if this_is_ui {
                        local_owner
                    } else {
                        remote_owner
                    }
                }
            }
            (Some(owner), None) | (None, Some(owner)) => owner,
            (None, None) => "default".to_owned(),
        };
        if chosen != "default" && !merged.contains_key(&format!("profile:{chosen}")) {
            chosen = "default".to_owned();
        }

        for (key, profile) in merged.iter_mut() {
            if !key.starts_with("profile:") {
                continue;
            }
            let profile_id = key.trim_start_matches("profile:");
            let Some(ids) = profile.get_mut(field).and_then(Value::as_array_mut) else {
                continue;
            };
            if profile_id == chosen {
                if !ids
                    .iter()
                    .any(|member| member.as_str() == Some(id.as_str()))
                {
                    ids.push(Value::String(id.clone()));
                }
            } else {
                ids.retain(|member| member.as_str() != Some(id.as_str()));
            }
        }
    }
    conflicts
}

/// Normalizes references after record/profile removals so the merged state is
/// internally coherent before its effects are computed. Removing an action also
/// removes references to it from merged events, matching the database cascade.
/// Profile memberships cannot point at records absent from the merged library,
/// and the active id falls back to the default profile when its profile was
/// removed. Without this pass the sync base and published snapshot could retain
/// references that the committed catalog/database cannot represent.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn normalize_merged_references(merged: &mut BTreeMap<String, Value>) {
    let actions: BTreeSet<String> = merged
        .keys()
        .filter_map(|key| key.strip_prefix("action:").map(str::to_owned))
        .collect();
    let events: BTreeSet<String> = merged
        .keys()
        .filter_map(|key| key.strip_prefix("event:").map(str::to_owned))
        .collect();
    for (key, value) in merged.iter_mut() {
        if key.starts_with("event:") {
            if let Some(ids) = value.get_mut("actionIds").and_then(Value::as_array_mut) {
                ids.retain(|id| id.as_str().is_some_and(|id| actions.contains(id)));
            }
        } else if key.starts_with("profile:") {
            if let Some(ids) = value.get_mut("actionIds").and_then(Value::as_array_mut) {
                ids.retain(|id| id.as_str().is_some_and(|id| actions.contains(id)));
            }
            if let Some(ids) = value.get_mut("eventIds").and_then(Value::as_array_mut) {
                ids.retain(|id| id.as_str().is_some_and(|id| events.contains(id)));
            }
        }
    }
    let active_missing = merged
        .get(ACTIVE_KEY)
        .and_then(Value::as_str)
        .is_some_and(|active| {
            active != "default" && !merged.contains_key(&format!("profile:{active}"))
        });
    if active_missing {
        merged.insert(ACTIVE_KEY.to_owned(), Value::String("default".to_owned()));
    }
}

/// Merges two sides against their common base, record by record.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
fn merge_library(
    base: &BTreeMap<String, String>,
    base_profiles: &BTreeMap<String, Value>,
    local: &BTreeMap<String, Value>,
    remote: &BTreeMap<String, Value>,
    this_is_ui: bool,
) -> LibraryMerge {
    let keys: BTreeSet<&String> = base
        .keys()
        .chain(local.keys())
        .chain(remote.keys())
        .collect();
    let mut merge = LibraryMerge::default();
    for key in keys.iter().copied() {
        let local_value = local.get(key);
        let remote_value = remote.get(key);
        let local_digest = local_value.map(owner_library_digest);
        let remote_digest = remote_value.map(owner_library_digest);
        let chosen: Option<Value> = if local_digest == remote_digest {
            local_value.cloned()
        } else {
            let base_digest = base.get(key);
            let local_changed = local_digest.as_ref() != base_digest;
            let remote_changed = remote_digest.as_ref() != base_digest;
            match (local_value, remote_value) {
                (Some(l), Some(r))
                    if local_changed && remote_changed && key.starts_with("profile:") =>
                {
                    let (value, conflicts) =
                        merge_profile(base_profiles.get(key), l, r, this_is_ui);
                    merge.conflicts += conflicts;
                    Some(value)
                }
                _ if local_changed && remote_changed => {
                    merge.conflicts += 1;
                    if this_is_ui {
                        local_value.cloned()
                    } else {
                        remote_value.cloned()
                    }
                }
                _ if local_changed => local_value.cloned(),
                _ => remote_value.cloned(),
            }
        };
        let chosen_digest = chosen.as_ref().map(owner_library_digest);
        if chosen_digest != local_digest {
            merge.local_changes.insert(key.clone(), chosen.clone());
        }
        if chosen_digest != remote_digest {
            merge.publish = true;
        }
        if let Some(value) = chosen {
            merge.merged.insert(key.clone(), value);
        }
    }
    merge.conflicts += reconcile_unique_record_ownership(
        &mut merge.merged,
        base,
        base_profiles,
        local,
        remote,
        this_is_ui,
    );
    normalize_merged_references(&mut merge.merged);
    // Recompute the effects after cascade normalization. The normalized merged
    // state is authoritative for both the local batch and the Cloud snapshot.
    merge.local_changes.clear();
    merge.publish = false;
    for key in keys.iter().copied() {
        let chosen = merge.merged.get(key);
        let chosen_digest = chosen.map(owner_library_digest);
        if chosen_digest != local.get(key).map(owner_library_digest) {
            merge.local_changes.insert(key.clone(), chosen.cloned());
        }
        if chosen_digest != remote.get(key).map(owner_library_digest) {
            merge.publish = true;
        }
    }
    merge
}

/// The snapshot published to the Cloud: one atomic v2 document whose logical
/// profile sections make ownership explicit. The sections are not independent
/// server records; keeping them inside the existing compare-and-set record
/// preserves atomic publication while making ownership/profile scope precise.
#[cfg(all(feature = "cloud-auth", feature = "persistence"))]
fn published_snapshot(
    host_id: &str,
    host_instance_id: &str,
    revision: &str,
    catalog: &OwnerLibraryCatalog,
    merged: &BTreeMap<String, Value>,
    migration: Option<Value>,
) -> Value {
    let mut sections: BTreeMap<String, (Vec<Value>, Vec<Value>)> = BTreeMap::new();
    sections.insert("default".to_owned(), (Vec::new(), Vec::new()));
    for pack in &catalog.packs {
        sections.insert(pack.id.clone(), (Vec::new(), Vec::new()));
    }

    // Custom-profile membership order is part of the catalog value. Build those
    // sections in manifest order rather than sorted record-key order; otherwise
    // parsing the published document would produce a different profile digest
    // and synchronization could oscillate without any user-visible change.
    for pack in &catalog.packs {
        let section = sections
            .get_mut(&pack.id)
            .expect("every catalog pack has a profile section");
        for id in &pack.action_ids {
            if let Some(record) = merged.get(&format!("action:{id}")) {
                section.0.push(record.clone());
            }
        }
        for id in &pack.event_ids {
            if let Some(record) = merged.get(&format!("event:{id}")) {
                section.1.push(record.clone());
            }
        }
    }
    for (key, value) in merged {
        let (is_action, id) = if let Some(id) = key.strip_prefix("action:") {
            (true, id)
        } else if let Some(id) = key.strip_prefix("event:") {
            (false, id)
        } else {
            continue;
        };
        let owned = catalog.packs.iter().any(|pack| {
            if is_action {
                pack.action_ids.iter().any(|member| member == id)
            } else {
                pack.event_ids.iter().any(|member| member == id)
            }
        });
        if owned {
            continue;
        }
        let section = sections
            .get_mut("default")
            .expect("the default profile section is always present");
        if is_action {
            section.0.push(value.clone());
        } else {
            section.1.push(value.clone());
        }
    }

    let mut profiles = serde_json::Map::new();
    for (id, (actions, events)) in sections {
        profiles.insert(
            id,
            serde_json::json!({
                "actions": actions,
                "events": events,
            }),
        );
    }
    let metadata: Vec<Value> = catalog
        .packs
        .iter()
        .map(|pack| {
            serde_json::json!({
                "id": pack.id,
                "name": pack.name,
                "description": pack.description,
            })
        })
        .collect();
    let template_ids: Vec<Value> = catalog
        .templates
        .iter()
        .filter_map(|template| template.get("id").and_then(Value::as_str))
        .map(|id| Value::String(id.to_owned()))
        .collect();
    let mut snapshot = serde_json::json!({
        "format": LIBRARY_SYNC_V2_FORMAT,
        "hostId": host_id,
        "hostInstanceId": host_instance_id,
        "revision": revision,
        "manifest": {
            "activeProfile": catalog.active_id,
            "profiles": metadata,
            "templates": template_ids,
        },
        "profiles": Value::Object(profiles),
        "templates": catalog.templates,
    });
    if let Some(migration) = migration {
        snapshot
            .as_object_mut()
            .expect("the published snapshot is an object")
            .insert("migration".to_owned(), migration);
    }
    snapshot
}

#[cfg(all(feature = "cloud-auth", feature = "persistence"))]
struct LibrarySyncCapture {
    base: LibrarySyncBase,
    local_version: i64,
    catalog: OwnerLibraryCatalog,
    catalog_revision: i64,
    stored_revision: String,
    local_map: BTreeMap<String, Value>,
    host_id: String,
    host_instance_id: String,
}

#[cfg(all(feature = "cloud-auth", feature = "persistence"))]
fn sync_storage_error(error: crate::db::DatabaseError) -> OperationError {
    match error {
        crate::db::DatabaseError::LibraryDefinitionConflict => OperationError::conflict(
            "automation library changed while syncing; review the library and retry",
        ),
        crate::db::DatabaseError::SnapshotTooLarge => OperationError {
            code: "too_large",
            message: "automation library sync state exceeds its bounded budget".into(),
            data: None,
        },
        other => OperationError::internal(other.to_string()),
    }
}

#[cfg(all(feature = "cloud-auth", feature = "persistence"))]
fn sync_worker_error() -> OperationError {
    OperationError::unavailable("automation library sync worker is unavailable")
}

#[cfg(all(feature = "cloud-auth", feature = "persistence"))]
fn encode_sync_base(base: &LibrarySyncBase) -> Result<String, OperationError> {
    serde_json::to_string(base)
        .map_err(|_| OperationError::internal("automation library sync base is unavailable"))
}

impl AppCore {
    /// Captures the complete local merge input and its write fence in one
    /// blocking SQLite read transaction. This method itself is synchronous and
    /// is only called inside `spawn_blocking` by an async sync pass.
    #[cfg(all(feature = "cloud-auth", feature = "persistence"))]
    fn capture_library_sync_state(&self) -> Result<LibrarySyncCapture, OperationError> {
        let raw = self
            .db
            .automation_library_sync_state_load_or_migrate(LIBRARY_SYNC_BASE_KEY)
            .map_err(sync_storage_error)?;
        let base = match raw {
            Some(raw) => serde_json::from_str(&raw).unwrap_or_else(|error| {
                tracing::warn!(%error, "discarding corrupt automation library sync base");
                LibrarySyncBase::default()
            }),
            None => LibrarySyncBase::default(),
        };
        let service = self
            .collaboration()
            .map_err(super::commands::service_error)?;
        let (catalog, stored_revision, definitions, local_version) = self
            .db
            .automation_library_sync_snapshot()
            .map_err(sync_storage_error)?;
        let catalog_revision = stored_revision.parse::<i64>().map_err(|_| {
            OperationError::internal("automation library catalog revision is unavailable")
        })?;
        let mut local_map = record_map(&definitions.value)?;
        local_map.extend(catalog_map(&catalog)?);
        Ok(LibrarySyncCapture {
            base,
            local_version,
            catalog,
            catalog_revision,
            stored_revision,
            local_map,
            host_id: service.host_id().into(),
            host_instance_id: service.instance_id().into(),
        })
    }

    /// Advances the durable agreement base only when no local write has moved
    /// the library since the commit/capture the base describes. A fence miss is
    /// safe: the next pass recomputes from the older base rather than treating
    /// the concurrent local write as already-synced state.
    #[cfg(all(feature = "cloud-auth", feature = "persistence"))]
    async fn advance_library_sync_base(
        self: &std::sync::Arc<Self>,
        expected_library_version: i64,
        base: &LibrarySyncBase,
    ) -> Result<(), OperationError> {
        let raw = encode_sync_base(base)?;
        let core = self.clone();
        let advanced = tokio::task::spawn_blocking(move || {
            let _writer = core.automation_gate()?;
            core.db
                .automation_library_sync_state_advance(expected_library_version, &raw)
                .map_err(sync_storage_error)
        })
        .await
        .map_err(|_| sync_worker_error())??;
        if advanced {
            Ok(())
        } else {
            Err(OperationError::conflict(
                "automation library changed while syncing; review the library and retry",
            ))
        }
    }

    /// The origin attributed to local pushes. Defaults to `"agent"`; the
    /// desktop calls this with `"ui"` once at startup.
    pub fn set_sync_origin(&self, origin: &str) {
        let value = if origin == "ui" { "ui" } else { "agent" };
        let mut current = recover_mutex(&self.sync_origin, "automation sync origin");
        *current = value.to_owned();
    }

    pub fn sync_origin(&self) -> &'static str {
        let current = recover_mutex(&self.sync_origin, "automation sync origin");
        if current.as_str() == "ui" {
            "ui"
        } else {
            "agent"
        }
    }

    /// Publishes the library-change domain event with the new revision.
    #[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
    fn publish_automation_library_changed(&self, revision: &str) {
        self.events
            .publish_domain(crate::events::DomainEvent::WorkflowChanged {
                kind: AUTOMATION_LIBRARY_CHANGED_EVENT.to_owned(),
                id: "library".to_owned(),
                change: revision.to_owned(),
            });
    }

    /// One sync pass: fetch the Cloud record, capture a fenced local snapshot,
    /// merge both sides against the durable base, commit local effects as one
    /// transaction, publish the merged snapshot when needed, and only then
    /// advance the agreement base while the exact local fence still holds.
    #[cfg(all(feature = "cloud-auth", feature = "persistence"))]
    pub async fn automation_library_sync_now(
        self: &std::sync::Arc<Self>,
    ) -> Result<LibrarySyncResult, OperationError> {
        let _pass = self.automation_library_sync_gate.lock().await;
        let this_is_ui = self.sync_origin() == "ui";
        let origin = self.sync_origin();
        let session = self
            .cloud
            .auth()
            .session()
            .await
            .ok_or_else(|| OperationError::unavailable("Cloud sign-in is required"))?;
        let (remote, server_token) = match session.library_get().await.map_err(cloud_error)? {
            Some((record, token)) => (Some(LibrarySyncRecord::from(record)), Some(token)),
            None => (None, None),
        };
        let cursor = session.library_head().await.map_err(cloud_error)?;
        let refused = |message: String| LibrarySyncResult {
            action: LibrarySyncAction::ApplyRemote,
            revision: server_token.clone().unwrap_or_default(),
            conflicts: 1,
            rejection: Some(message),
        };

        let remote_map = match remote.as_ref() {
            Some(record) => match remote_record_state(record) {
                Ok(state) => state,
                Err(error) => {
                    return Ok(refused(format!("{}: {}", error.code, error.message)));
                }
            },
            None => BTreeMap::new(),
        };
        for (key, value) in &remote_map {
            if is_record_key(key) {
                if let Err(error) = super::owner_definition::validate_source(value) {
                    return Ok(refused(format!("{}: {}", error.code, error.message)));
                }
            }
        }

        let core = self.clone();
        let capture = tokio::task::spawn_blocking(move || core.capture_library_sync_state())
            .await
            .map_err(|_| sync_worker_error())??;

        // Nothing moved on either side since the base. Only the cursor needs
        // to catch up, and even that write is fenced on the unchanged library.
        let needs_format_migration = remote
            .as_ref()
            .is_some_and(|record| record.schema_version != 2);
        if remote.is_some()
            && !needs_format_migration
            && capture.base.local_version == Some(capture.local_version)
            && server_token == capture.base.revision
        {
            self.advance_library_sync_base(
                capture.local_version,
                &LibrarySyncBase {
                    cursor,
                    ..capture.base.clone()
                },
            )
            .await?;
            return Ok(LibrarySyncResult {
                action: LibrarySyncAction::Nothing,
                revision: capture.base.revision.clone().unwrap_or_default(),
                conflicts: 0,
                rejection: None,
            });
        }

        // With no Cloud record there is nothing to be removed from: the base is treated
        // as empty, so local records are kept and published instead of being deleted.
        let base_records = if remote.is_some() {
            capture.base.records.clone()
        } else {
            BTreeMap::new()
        };
        let base_profiles = if remote.is_some() {
            capture.base.profiles.clone()
        } else {
            BTreeMap::new()
        };
        let mut merge = merge_library(
            &base_records,
            &base_profiles,
            &capture.local_map,
            &remote_map,
            this_is_ui,
        );
        // Even a content-identical legacy document is republished once in the
        // profile-scoped v2 shape. The compare-and-set publication remains the
        // migration fence: only one host can perform that replacement.
        merge.publish |= needs_format_migration;

        // Everything is checked before the first write.
        let merged_catalog = match merged_catalog(&merge.merged) {
            Ok(merged) => merged,
            Err(error) => return Ok(refused(format!("{}: {}", error.code, error.message))),
        };
        if let Err(error) = self.db.check_automation_catalog(&merged_catalog) {
            return Ok(refused(format!("invalid_params: merged catalog: {error}")));
        }
        let record_changes: BTreeMap<String, Option<Value>> = merge
            .local_changes
            .iter()
            .filter(|(key, _)| is_record_key(key))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        let catalog_changed = merge.local_changes.keys().any(|key| is_catalog_key(key));
        let mut changes = Vec::new();
        for (key, value) in &record_changes {
            let (kind, id) = split_key(key)
                .ok_or_else(|| OperationError::internal("automation sync record key is invalid"))?;
            changes.push(crate::db::AutomationLibrarySyncChange {
                kind,
                id: id.to_owned(),
                record: value.clone(),
            });
        }

        let batch = crate::db::AutomationLibrarySyncBatch {
            fence_version: capture.local_version,
            expected_catalog_revision: capture.catalog_revision,
            catalog: catalog_changed.then_some(merged_catalog.clone()),
            changes,
        };
        let core = self.clone();
        let applied = tokio::task::spawn_blocking(move || {
            let _writer = core.automation_gate()?;
            let applied = core
                .db
                .apply_automation_library_sync_batch(batch)
                .map_err(sync_storage_error)?;
            if applied.changed {
                core.refresh_automation_snapshot_locked()?;
            }
            Ok::<_, OperationError>(applied)
        })
        .await
        .map_err(|_| sync_worker_error())??;

        let mut revision = server_token.clone().unwrap_or_default();
        let mut token_after = server_token.clone();
        if merge.publish {
            // Do not publish a snapshot computed from a fence that a local
            // write has already invalidated. The race that remains after this
            // check is recoverable because the base below cannot advance past
            // that write.
            let core = self.clone();
            let expected = applied.local_version;
            let current = tokio::task::spawn_blocking(move || {
                core.db
                    .automation_library_version()
                    .map_err(sync_storage_error)
            })
            .await
            .map_err(|_| sync_worker_error())??;
            if current != expected {
                return Err(OperationError::conflict(
                    "automation library changed while syncing; review the library and retry",
                ));
            }
            let snapshot = published_snapshot(
                &capture.host_id,
                &capture.host_instance_id,
                &capture.stored_revision,
                &merged_catalog,
                &merge.merged,
                publication_migration(remote.as_ref(), server_token.as_deref(), &capture.host_id),
            );
            let record = cloud_client::LibraryRecord {
                schema_version: 2,
                origin: origin.to_owned(),
                revision: applied.local_version.to_string(),
                snapshot,
                updated_at: None,
            };
            let token = session
                .library_put(&record, server_token.as_deref())
                .await
                .map_err(cloud_error)?;
            revision = token.clone();
            token_after = Some(token);
        }

        // The base is only a lagging agreement cache. If publication failed,
        // this point is never reached; if its outcome was uncertain, the next
        // pass converges because this base was not advanced. If a local write
        // intervened, the conditional write refuses to include it in the base.
        self.advance_library_sync_base(
            applied.local_version,
            &LibrarySyncBase {
                local_version: Some(applied.local_version),
                revision: token_after,
                cursor,
                records: merge
                    .merged
                    .iter()
                    .map(|(key, value)| (key.clone(), owner_library_digest(value)))
                    .collect(),
                profiles: merge
                    .merged
                    .iter()
                    .filter(|(key, _)| key.starts_with("profile:"))
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect(),
            },
        )
        .await?;

        let changed = !merge.local_changes.is_empty() || merge.publish;
        let action = if merge.conflicts > 0 {
            if this_is_ui {
                LibrarySyncAction::PushLocalWinsConflict
            } else {
                LibrarySyncAction::ApplyRemoteWinsConflict
            }
        } else if !merge.local_changes.is_empty() {
            LibrarySyncAction::ApplyRemote
        } else if merge.publish {
            LibrarySyncAction::PushLocal
        } else {
            LibrarySyncAction::Nothing
        };
        if changed {
            self.publish_automation_library_changed(&revision);
        }
        Ok(LibrarySyncResult {
            action,
            revision,
            conflicts: merge.conflicts,
            rejection: None,
        })
    }

    /// Replaces a Cloud library record that cannot be read with this device's
    /// fenced local snapshot. Local writes during the network operation prevent
    /// the base from advancing, so they are never mistaken for synced content.
    #[cfg(all(feature = "cloud-auth", feature = "persistence"))]
    pub async fn automation_library_sync_replace_unreadable(
        self: &std::sync::Arc<Self>,
    ) -> Result<LibrarySyncResult, OperationError> {
        let _pass = self.automation_library_sync_gate.lock().await;
        let origin = self.sync_origin();
        let session = self
            .cloud
            .auth()
            .session()
            .await
            .ok_or_else(|| OperationError::unavailable("Cloud sign-in is required"))?;
        let (remote, server_token) = match session.library_get().await.map_err(cloud_error)? {
            Some((record, token)) => (Some(LibrarySyncRecord::from(record)), Some(token)),
            None => (None, None),
        };
        let cursor = session.library_head().await.map_err(cloud_error)?;
        if let Some(record) = remote.as_ref() {
            if remote_record_state(record).is_ok() {
                return Err(OperationError::invalid(
                    "the Cloud library record is readable; use automation.library.sync.now",
                ));
            }
        }
        let core = self.clone();
        let capture = tokio::task::spawn_blocking(move || core.capture_library_sync_state())
            .await
            .map_err(|_| sync_worker_error())??;
        let snapshot = published_snapshot(
            &capture.host_id,
            &capture.host_instance_id,
            &capture.stored_revision,
            &capture.catalog,
            &capture.local_map,
            None,
        );
        let core = self.clone();
        let expected = capture.local_version;
        let current = tokio::task::spawn_blocking(move || {
            core.db
                .automation_library_version()
                .map_err(sync_storage_error)
        })
        .await
        .map_err(|_| sync_worker_error())??;
        if current != expected {
            return Err(OperationError::conflict(
                "automation library changed while syncing; review the library and retry",
            ));
        }
        let record = cloud_client::LibraryRecord {
            schema_version: 2,
            origin: origin.to_owned(),
            revision: capture.local_version.to_string(),
            snapshot,
            updated_at: None,
        };
        let token = session
            .library_put(&record, server_token.as_deref())
            .await
            .map_err(cloud_error)?;
        self.advance_library_sync_base(
            capture.local_version,
            &LibrarySyncBase {
                local_version: Some(capture.local_version),
                revision: Some(token.clone()),
                cursor,
                records: capture
                    .local_map
                    .iter()
                    .map(|(key, value)| (key.clone(), owner_library_digest(value)))
                    .collect(),
                profiles: capture
                    .local_map
                    .iter()
                    .filter(|(key, _)| key.starts_with("profile:"))
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect(),
            },
        )
        .await?;
        self.publish_automation_library_changed(&token);
        Ok(LibrarySyncResult {
            action: LibrarySyncAction::PushLocal,
            revision: token,
            conflicts: 0,
            rejection: None,
        })
    }

    /// Offline builds keep the same call shape but cannot sync.
    #[cfg(not(all(feature = "cloud-auth", feature = "persistence")))]
    pub async fn automation_library_sync_now(&self) -> Result<LibrarySyncResult, OperationError> {
        Err(OperationError::capability_unavailable(
            "automation library sync requires cloud-auth",
        ))
    }

    /// Offline builds keep the same call shape but cannot replace Cloud state.
    #[cfg(not(all(feature = "cloud-auth", feature = "persistence")))]
    pub async fn automation_library_sync_replace_unreadable(
        &self,
    ) -> Result<LibrarySyncResult, OperationError> {
        Err(OperationError::capability_unavailable(
            "automation library sync requires cloud-auth",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HostEmitter, NoopMediaHost};
    use serde_json::json;
    use std::sync::Arc;

    struct Emitter;
    impl HostEmitter for Emitter {
        fn emit(&self, _: crate::ipc::messages::HostMessage) {}
    }

    fn core() -> Arc<AppCore> {
        let root = std::env::temp_dir().join(format!(
            "tt-automation-library-sync-{}-{}",
            std::process::id(),
            fastrand::u64(..)
        ));
        let paths = crate::db::test_templates::materialize(&root);
        Arc::new(AppCore::with_paths(
            Arc::new(Emitter),
            Arc::new(NoopMediaHost),
            paths,
        ))
    }

    /// An event record; `name` is the only content that varies between versions.
    fn event(id: &str, name: &str) -> Value {
        json!({"id": id, "name": name, "enabled": false, "trigger": "tiktok.chat",
            "actionIds": [], "filters": [], "cooldownMs": 0, "cooldownScope": "global",
            "runMode": "all", "schemaVersion": 1})
    }

    fn action(id: &str, name: &str) -> Value {
        json!({"id": id, "name": name, "enabled": false, "typeId": "core.log",
            "config": {"message": "test"}})
    }

    /// Records keyed the way the sync keys them, from `(id, version)` pairs.
    fn side(records: &[(&str, &str)]) -> BTreeMap<String, Value> {
        records
            .iter()
            .map(|(id, name)| (format!("event:{id}"), event(id, name)))
            .collect()
    }

    /// The base digests of one side's records.
    fn base_of(records: &BTreeMap<String, Value>) -> BTreeMap<String, String> {
        records
            .iter()
            .map(|(key, value)| (key.clone(), owner_library_digest(value)))
            .collect()
    }

    #[test]
    fn changes_on_both_sides_to_different_records_are_both_kept() {
        // The regression behind the lost agent change: each side edits a different record.
        let base = side(&[("a", "v1"), ("b", "v1")]);
        let local = side(&[("a", "local-edit"), ("b", "v1")]);
        let remote = side(&[("a", "v1"), ("b", "remote-edit"), ("c", "remote-new")]);
        let merge = merge_library(&base_of(&base), &BTreeMap::new(), &local, &remote, true);
        assert_eq!(merge.conflicts, 0);
        assert!(merge.publish);
        assert_eq!(merge.merged["event:a"]["name"], "local-edit");
        assert_eq!(merge.merged["event:b"]["name"], "remote-edit");
        assert_eq!(merge.merged["event:c"]["name"], "remote-new");
        // Local keeps only what it does not have yet; the local edit is published.
        assert_eq!(
            merge.local_changes.keys().collect::<Vec<_>>(),
            vec!["event:b", "event:c"]
        );
    }

    #[test]
    fn same_record_conflict_goes_to_the_ui_version_on_the_ui_and_the_remote_version_on_agents() {
        let base = side(&[("a", "v1")]);
        let local = side(&[("a", "ui-edit")]);
        let remote = side(&[("a", "agent-edit")]);

        let ui = merge_library(&base_of(&base), &BTreeMap::new(), &local, &remote, true);
        assert_eq!(ui.conflicts, 1);
        assert_eq!(ui.merged["event:a"]["name"], "ui-edit");
        assert!(ui.local_changes.is_empty(), "the UI keeps its own version");
        assert!(ui.publish, "the Cloud gets the UI version");

        let agent = merge_library(&base_of(&base), &BTreeMap::new(), &local, &remote, false);
        assert_eq!(agent.conflicts, 1);
        assert_eq!(agent.merged["event:a"]["name"], "agent-edit");
        assert_eq!(
            agent.local_changes["event:a"],
            Some(remote["event:a"].clone())
        );
        assert!(
            !agent.publish,
            "the Cloud already holds the winning version"
        );
    }

    #[test]
    fn a_local_removal_is_published_and_a_remote_removal_is_applied_locally() {
        let base = side(&[("gone-local", "v1"), ("gone-remote", "v1")]);
        let local = side(&[("gone-remote", "v1")]);
        let remote = side(&[("gone-local", "v1")]);
        let merge = merge_library(&base_of(&base), &BTreeMap::new(), &local, &remote, false);
        assert!(!merge.merged.contains_key("event:gone-local"));
        assert!(!merge.merged.contains_key("event:gone-remote"));
        // The local removal is already true locally: it is published, not written.
        assert!(!merge.local_changes.contains_key("event:gone-local"));
        // The remote removal is applied locally; nothing is left to publish for it.
        assert_eq!(merge.local_changes["event:gone-remote"], None);
        assert!(merge.publish);
    }

    #[test]
    fn a_merged_action_removal_also_merges_the_reference_cascade() {
        let mut base = side(&[("e", "v1")]);
        base.insert("action:a".into(), action("a", "v1"));
        base.get_mut("event:e").unwrap()["actionIds"] = json!(["a"]);
        let local = base.clone();
        let mut remote = base.clone();
        remote.remove("action:a");

        let merge = merge_library(&base_of(&base), &BTreeMap::new(), &local, &remote, false);
        assert!(!merge.merged.contains_key("action:a"));
        assert_eq!(merge.merged["event:e"]["actionIds"], json!([]));
        assert_eq!(merge.local_changes["action:a"], None);
        assert_eq!(
            merge.local_changes["event:e"].as_ref().unwrap()["actionIds"],
            json!([])
        );
        assert!(
            merge.publish,
            "the normalized event is published back when the remote snapshot still has the dangling reference"
        );
    }

    #[test]
    fn identical_sides_need_nothing() {
        let records = side(&[("a", "v1")]);
        let merge = merge_library(
            &base_of(&records),
            &BTreeMap::new(),
            &records,
            &records,
            true,
        );
        assert_eq!(
            merge,
            LibraryMerge {
                merged: records.clone(),
                ..Default::default()
            }
        );
    }

    #[test]
    fn the_first_sync_is_a_union_of_both_sides() {
        let local = side(&[("mine", "v1")]);
        let remote = side(&[("theirs", "v1")]);
        let merge = merge_library(&BTreeMap::new(), &BTreeMap::new(), &local, &remote, true);
        assert_eq!(merge.merged.len(), 2);
        assert_eq!(
            merge.local_changes.keys().collect::<Vec<_>>(),
            vec!["event:theirs"]
        );
        assert!(merge.publish);
    }

    #[test]
    fn a_remote_snapshot_without_its_lists_is_refused_not_read_as_empty() {
        assert!(remote_records(&json!({"unexpected": true})).is_err());
        assert!(remote_records(&json!({"definitions": {"actions": []}})).is_err());
        assert!(remote_records(&json!({"definitions": {"actions": [], "events": []}})).is_ok());
    }

    #[test]
    fn applying_a_remote_change_does_not_look_like_a_local_edit_on_the_next_pass() {
        let remote = side(&[("a", "v2")]);
        let base_after_apply = base_of(&remote);
        let merge = merge_library(&base_after_apply, &BTreeMap::new(), &remote, &remote, false);
        assert_eq!(
            merge,
            LibraryMerge {
                merged: remote.clone(),
                ..Default::default()
            }
        );
    }

    fn profile(id: &str, name: &str) -> Value {
        json!({"id": id, "name": name, "description": "", "eventIds": [], "actionIds": []})
    }

    fn template(id: &str, title: &str) -> Value {
        json!({"id": id, "title": title})
    }

    #[test]
    fn a_profile_edit_on_one_side_and_a_new_template_on_the_other_both_survive() {
        let base_catalog = OwnerLibraryCatalog {
            packs: vec![serde_json::from_value(profile("p1", "Shows")).unwrap()],
            active_id: "default".to_owned(),
            templates: Vec::new(),
        };
        let base = catalog_map(&base_catalog).unwrap();
        let local = catalog_map(&OwnerLibraryCatalog {
            templates: vec![template("t-local", "Local template")],
            ..base_catalog.clone()
        })
        .unwrap();
        let remote = catalog_map(&OwnerLibraryCatalog {
            packs: vec![serde_json::from_value(profile("p1", "Renamed remotely")).unwrap()],
            ..base_catalog.clone()
        })
        .unwrap();
        let merge = merge_library(&base_of_map(&base), &BTreeMap::new(), &local, &remote, true);
        assert_eq!(merge.conflicts, 0);
        let merged = merged_catalog(&merge.merged).unwrap();
        assert_eq!(merged.packs[0].name, "Renamed remotely");
        assert_eq!(merged.templates.len(), 1, "the local template is kept");
        assert_eq!(merged.templates[0]["id"], "t-local");
        assert!(merge.publish);
    }

    fn profile_values(map: &BTreeMap<String, Value>) -> BTreeMap<String, Value> {
        map.iter()
            .filter(|(key, _)| key.starts_with("profile:"))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect()
    }

    fn transfer_fixture() -> (
        BTreeMap<String, Value>,
        BTreeMap<String, Value>,
        BTreeMap<String, Value>,
    ) {
        let mut base = catalog_map(&OwnerLibraryCatalog {
            packs: vec![
                serde_json::from_value(profile("pa", "A")).unwrap(),
                serde_json::from_value(profile("pb", "B")).unwrap(),
            ],
            active_id: "default".into(),
            templates: Vec::new(),
        })
        .unwrap();
        base.insert("event:e".into(), event("e", "v1"));
        let mut local = base.clone();
        local
            .get_mut("profile:pa")
            .unwrap()
            .get_mut("eventIds")
            .and_then(Value::as_array_mut)
            .unwrap()
            .push(json!("e"));
        let mut remote = base.clone();
        remote
            .get_mut("profile:pb")
            .unwrap()
            .get_mut("eventIds")
            .and_then(Value::as_array_mut)
            .unwrap()
            .push(json!("e"));
        (base, local, remote)
    }

    #[test]
    fn concurrent_transfers_to_different_profiles_keep_exactly_one_owner() {
        let (base, local, remote) = transfer_fixture();
        let base_profiles = profile_values(&base);
        let ui = merge_library(&base_of_map(&base), &base_profiles, &local, &remote, true);
        assert_eq!(ui.conflicts, 1);
        assert_eq!(ui.merged["profile:pa"]["eventIds"], json!(["e"]));
        assert_eq!(ui.merged["profile:pb"]["eventIds"], json!([]));

        let agent = merge_library(&base_of_map(&base), &base_profiles, &local, &remote, false);
        assert_eq!(agent.conflicts, 1);
        assert_eq!(agent.merged["profile:pa"]["eventIds"], json!([]));
        assert_eq!(agent.merged["profile:pb"]["eventIds"], json!(["e"]));
    }

    #[test]
    fn transfer_to_default_conflicts_with_transfer_to_another_profile() {
        let (mut base, _, _) = transfer_fixture();
        base.get_mut("profile:pa")
            .unwrap()
            .get_mut("eventIds")
            .and_then(Value::as_array_mut)
            .unwrap()
            .push(json!("e"));
        let mut local = base.clone();
        local
            .get_mut("profile:pa")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("eventIds".into(), json!([]));
        let mut remote = base.clone();
        remote
            .get_mut("profile:pa")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("eventIds".into(), json!([]));
        remote
            .get_mut("profile:pb")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("eventIds".into(), json!(["e"]));

        let ui = merge_library(
            &base_of_map(&base),
            &profile_values(&base),
            &local,
            &remote,
            true,
        );
        assert_eq!(ui.conflicts, 1);
        assert_eq!(ui.merged["profile:pa"]["eventIds"], json!([]));
        assert_eq!(ui.merged["profile:pb"]["eventIds"], json!([]));

        let agent = merge_library(
            &base_of_map(&base),
            &profile_values(&base),
            &local,
            &remote,
            false,
        );
        assert_eq!(agent.conflicts, 1);
        assert_eq!(agent.merged["profile:pa"]["eventIds"], json!([]));
        assert_eq!(agent.merged["profile:pb"]["eventIds"], json!(["e"]));
    }

    #[test]
    fn a_one_sided_transfer_moves_ownership_without_a_conflict() {
        let (mut base, _, _) = transfer_fixture();
        base.get_mut("profile:pa")
            .unwrap()
            .get_mut("eventIds")
            .and_then(Value::as_array_mut)
            .unwrap()
            .push(json!("e"));
        let mut local = base.clone();
        local
            .get_mut("profile:pa")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("eventIds".into(), json!([]));
        local
            .get_mut("profile:pb")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("eventIds".into(), json!(["e"]));
        let remote = base.clone();
        let merge = merge_library(
            &base_of_map(&base),
            &profile_values(&base),
            &local,
            &remote,
            true,
        );
        assert_eq!(merge.conflicts, 0);
        assert_eq!(merge.merged["profile:pa"]["eventIds"], json!([]));
        assert_eq!(merge.merged["profile:pb"]["eventIds"], json!(["e"]));
    }

    #[test]
    fn a_missing_active_profile_falls_back_to_the_default_profile() {
        // The active id names a profile that is not in the merged state.
        let mut merged = BTreeMap::new();
        merged.insert(ACTIVE_KEY.to_owned(), Value::String("p-removed".to_owned()));
        assert_eq!(merged_catalog(&merged).unwrap().active_id, "default");
    }

    #[test]
    fn a_catalog_with_duplicate_template_ids_is_refused() {
        let catalog = OwnerLibraryCatalog {
            packs: Vec::new(),
            active_id: "default".to_owned(),
            templates: vec![template("same", "a"), template("same", "b")],
        };
        assert!(catalog_map(&catalog).is_err());
    }

    fn base_of_map(map: &BTreeMap<String, Value>) -> BTreeMap<String, String> {
        map.iter()
            .map(|(key, value)| (key.clone(), owner_library_digest(value)))
            .collect()
    }

    #[test]
    fn both_sides_adding_members_to_one_profile_keep_both_additions() {
        let base = json!({"id": "p1", "name": "Shows", "description": "", "eventIds": ["a"], "actionIds": []});
        let local = json!({"id": "p1", "name": "Shows", "description": "", "eventIds": ["a", "ui-new"], "actionIds": []});
        let remote = json!({"id": "p1", "name": "Shows", "description": "", "eventIds": ["a", "agent-new"], "actionIds": []});
        let (merged, conflicts) = merge_profile(Some(&base), &local, &remote, true);
        assert_eq!(conflicts, 0, "membership additions are not a conflict");
        assert_eq!(merged["eventIds"], json!(["a", "ui-new", "agent-new"]));
    }

    #[test]
    fn a_removal_on_one_side_applies_and_an_addition_on_the_other_survives() {
        let base = vec!["a".to_owned(), "b".to_owned()];
        let local = vec!["a".to_owned()];
        let remote = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];
        assert_eq!(merge_id_sets(&base, &local, &remote), vec!["a", "c"]);
    }

    #[test]
    fn two_different_profile_names_are_a_conflict_that_follows_the_side_rule() {
        let base = json!({"id": "p1", "name": "Shows", "description": "", "eventIds": [], "actionIds": []});
        let local = json!({"id": "p1", "name": "UI name", "description": "", "eventIds": [], "actionIds": []});
        let remote = json!({"id": "p1", "name": "Agent name", "description": "", "eventIds": [], "actionIds": []});
        let (ui, ui_conflicts) = merge_profile(Some(&base), &local, &remote, true);
        assert_eq!((ui["name"].clone(), ui_conflicts), (json!("UI name"), 1));
        let (agent, agent_conflicts) = merge_profile(Some(&base), &local, &remote, false);
        assert_eq!(
            (agent["name"].clone(), agent_conflicts),
            (json!("Agent name"), 1)
        );
    }

    #[test]
    fn merged_events_and_profiles_drop_references_to_a_removed_action() {
        let mut owned_profile = profile("p1", "Shows");
        owned_profile["eventIds"] = json!(["e"]);
        owned_profile["actionIds"] = json!(["a"]);
        let mut owned_event = event("e", "base");
        owned_event["actionIds"] = json!(["a"]);
        let base = BTreeMap::from([
            ("action:a".to_owned(), action("a", "base")),
            ("event:e".to_owned(), owned_event.clone()),
            ("profile:p1".to_owned(), owned_profile.clone()),
        ]);
        let mut remote = base.clone();
        remote.remove("action:a");
        let merge = merge_library(
            &base_of(&base),
            &BTreeMap::from([("profile:p1".to_owned(), owned_profile)]),
            &base,
            &remote,
            true,
        );
        assert_eq!(merge.merged["event:e"]["actionIds"], json!([]));
        assert_eq!(merge.merged["profile:p1"]["actionIds"], json!([]));
        assert_eq!(merge.merged["profile:p1"]["eventIds"], json!(["e"]));
        assert_eq!(merge.local_changes.get("action:a"), Some(&None));
        assert!(matches!(
            merge.local_changes.get("event:e"),
            Some(Some(value)) if value["actionIds"] == json!([])
        ));
        assert!(matches!(
            merge.local_changes.get("profile:p1"),
            Some(Some(value)) if value["actionIds"] == json!([])
        ));
    }

    #[test]
    fn a_removed_active_profile_is_normalized_before_sync_effects_are_computed() {
        let base = BTreeMap::from([
            ("profile:p1".to_owned(), profile("p1", "Shows")),
            (ACTIVE_KEY.to_owned(), Value::String("p1".to_owned())),
        ]);
        let mut remote = base.clone();
        remote.remove("profile:p1");
        let merge = merge_library(
            &base_of(&base),
            &BTreeMap::from([("profile:p1".to_owned(), profile("p1", "Shows"))]),
            &base,
            &remote,
            true,
        );
        assert_eq!(merge.merged.get("profile:p1"), None);
        assert_eq!(
            merge.merged[ACTIVE_KEY],
            Value::String("default".to_owned())
        );
        assert_eq!(
            merge.local_changes.get(ACTIVE_KEY),
            Some(&Some(Value::String("default".to_owned())))
        );
    }

    #[test]
    fn v2_publication_round_trips_profile_scoped_ownership() {
        let pack = OwnerLibraryPack {
            id: "stage".into(),
            name: "Stage".into(),
            description: "Live show".into(),
            event_ids: vec!["owned-event".into()],
            action_ids: vec!["owned-action".into()],
        };
        let catalog = OwnerLibraryCatalog {
            packs: vec![pack],
            active_id: "stage".into(),
            templates: vec![template("template-one", "Template")],
        };
        let mut merged = catalog_map(&catalog).unwrap();
        merged.insert("event:owned-event".into(), event("owned-event", "owned"));
        merged.insert(
            "action:owned-action".into(),
            action("owned-action", "owned"),
        );
        merged.insert(
            "event:default-event".into(),
            event("default-event", "default"),
        );

        let snapshot = published_snapshot("host", "instance", "7", &catalog, &merged, None);
        assert_eq!(snapshot["format"], json!(LIBRARY_SYNC_V2_FORMAT));
        assert_eq!(
            snapshot["profiles"]["stage"]["events"][0]["id"],
            json!("owned-event")
        );
        assert_eq!(
            snapshot["profiles"]["default"]["events"][0]["id"],
            json!("default-event")
        );
        assert_eq!(remote_state(&snapshot).unwrap(), merged);
    }

    #[test]
    fn v2_remote_rejects_duplicate_record_ownership() {
        let snapshot = json!({
            "format": LIBRARY_SYNC_V2_FORMAT,
            "hostId": "host",
            "hostInstanceId": "instance",
            "revision": "1",
            "manifest": {
                "activeProfile": "stage",
                "profiles": [{"id":"stage","name":"Stage","description":""}],
                "templates": []
            },
            "profiles": {
                "default": {"actions": [], "events": [event("shared", "one")]},
                "stage": {"actions": [], "events": [event("shared", "two")]}
            },
            "templates": []
        });
        assert!(remote_state(&snapshot).is_err());
    }

    #[test]
    fn v2_remote_rewrites_section_membership_as_profile_ownership() {
        let snapshot = json!({
            "format": LIBRARY_SYNC_V2_FORMAT,
            "hostId": "host",
            "hostInstanceId": "instance",
            "revision": "1",
            "manifest": {
                "activeProfile": "stage",
                "profiles": [{"id":"stage","name":"Stage","description":""}],
                "templates": []
            },
            "profiles": {
                "default": {"actions": [], "events": []},
                "stage": {"actions": [action("a", "owned")], "events": [event("e", "owned")]}
            },
            "templates": []
        });
        let state = remote_state(&snapshot).unwrap();
        assert_eq!(state["profile:stage"]["eventIds"], json!(["e"]));
        assert_eq!(state["profile:stage"]["actionIds"], json!(["a"]));
        assert_eq!(state["event:e"]["name"], json!("owned"));
        assert_eq!(state["action:a"]["name"], json!("owned"));
    }

    #[test]
    fn v2_publication_preserves_custom_profile_membership_order() {
        let pack = OwnerLibraryPack {
            id: "stage".into(),
            name: "Stage".into(),
            description: String::new(),
            event_ids: vec!["z-event".into(), "a-event".into()],
            action_ids: vec!["z-action".into(), "a-action".into()],
        };
        let catalog = OwnerLibraryCatalog {
            packs: vec![pack],
            active_id: "default".into(),
            templates: Vec::new(),
        };
        let mut merged = catalog_map(&catalog).unwrap();
        for id in ["a-event", "z-event"] {
            merged.insert(format!("event:{id}"), event(id, id));
        }
        for id in ["a-action", "z-action"] {
            merged.insert(format!("action:{id}"), action(id, id));
        }
        let snapshot = published_snapshot("host", "instance", "1", &catalog, &merged, None);
        assert_eq!(remote_state(&snapshot).unwrap(), merged);
    }

    #[test]
    fn malformed_v2_sections_are_rejected_without_panicking() {
        let mut snapshot = json!({
            "format": LIBRARY_SYNC_V2_FORMAT,
            "hostId": "host",
            "hostInstanceId": "instance",
            "revision": "1",
            "profiles": {"default": {"actions": [], "events": []}},
            "templates": []
        });
        assert!(remote_state(&snapshot).is_err());
        snapshot["manifest"] = json!({"activeProfile":"default","profiles":[],"templates":[]});
        snapshot["profiles"]["default"]
            .as_object_mut()
            .unwrap()
            .remove("events");
        assert!(remote_state(&snapshot).is_err());
    }

    #[test]
    fn envelope_schema_must_match_the_snapshot_format() {
        let v1_snapshot = json!({
            "catalog": {"packs": [], "activeId": "default", "templates": []},
            "definitions": {"actions": [], "events": []}
        });
        let v2_snapshot = published_snapshot(
            "host",
            "instance",
            "1",
            &OwnerLibraryCatalog::default(),
            &BTreeMap::new(),
            None,
        );
        let record = |schema_version, snapshot| LibrarySyncRecord {
            schema_version,
            origin: "agent".into(),
            revision: "1".into(),
            snapshot,
        };
        assert!(remote_record_state(&record(1, v1_snapshot.clone())).is_ok());
        assert!(remote_record_state(&record(2, v2_snapshot.clone())).is_ok());
        assert!(remote_record_state(&record(1, v2_snapshot)).is_err());
        assert!(remote_record_state(&record(2, v1_snapshot)).is_err());
    }

    #[test]
    fn migrating_a_v1_snapshot_preserves_the_exact_flat_merge_state() {
        let catalog = OwnerLibraryCatalog {
            packs: vec![OwnerLibraryPack {
                id: "stage".into(),
                name: "Stage".into(),
                description: String::new(),
                event_ids: vec!["z-event".into(), "a-event".into()],
                action_ids: vec!["z-action".into()],
            }],
            active_id: "stage".into(),
            templates: vec![template("template-one", "Template")],
        };
        let actions = vec![action("z-action", "owned")];
        let events = vec![
            event("z-event", "owned z"),
            event("a-event", "owned a"),
            event("default-event", "default"),
        ];
        let legacy = json!({
            "catalog": serde_json::to_value(&catalog).unwrap(),
            "definitions": {"actions": actions, "events": events}
        });
        let flat = remote_state(&legacy).unwrap();
        let migrated = published_snapshot("host", "instance", "1", &catalog, &flat, None);
        assert_eq!(migrated["format"], json!(LIBRARY_SYNC_V2_FORMAT));
        assert_eq!(remote_state(&migrated).unwrap(), flat);
    }

    #[test]
    fn migration_metadata_is_created_for_v1_and_preserved_for_v2() {
        let v1 = LibrarySyncRecord {
            schema_version: 1,
            origin: "agent".into(),
            revision: "local-revision".into(),
            snapshot: json!({}),
        };
        let migration = publication_migration(Some(&v1), Some("44"), "host").unwrap();
        assert_eq!(migration["fromSchemaVersion"], json!(1));
        assert_eq!(migration["sourceRevision"], json!("local-revision"));
        assert_eq!(migration["sourceToken"], json!("44"));
        assert_eq!(migration["migratedByHostId"], json!("host"));

        let v2 = LibrarySyncRecord {
            schema_version: 2,
            snapshot: json!({"migration": migration.clone()}),
            ..v1
        };
        assert_eq!(
            publication_migration(Some(&v2), Some("45"), "other-host"),
            Some(migration)
        );
    }

    #[test]
    fn applied_change_publishes_library_event_with_new_revision() {
        let core = core();
        let mut events = core.events.subscribe_projection();
        core.publish_automation_library_changed("42");
        let event = events.try_recv().expect("library event was published");
        let envelope = event.to_envelope().expect("event serializes");
        assert_eq!(envelope.data["kind"], AUTOMATION_LIBRARY_CHANGED_EVENT);
        assert_eq!(envelope.data["change"], "42");
    }
}
