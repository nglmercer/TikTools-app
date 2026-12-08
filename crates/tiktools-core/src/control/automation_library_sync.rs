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

#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
mod merge;
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
use merge::{merge_library, published_snapshot};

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
#[cfg(all(feature = "cloud-auth", feature = "persistence"))]
fn is_record_key(key: &str) -> bool {
    key.starts_with("action:") || key.starts_with("event:")
}

/// Catalog part of a sync: profiles, templates and the active profile id.
#[cfg(all(feature = "cloud-auth", feature = "persistence"))]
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
mod tests;
