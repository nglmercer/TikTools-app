//! Canonical profile/template metadata is colocated with behavior records.
//! Legacy PointsDB keys are read once; no transaction writes both databases.
use super::{DatabaseError, DatabaseManager};
use crate::{
    collaboration::{ResourceKind, ResourceVersion, Versioned},
    control::{
        owner_library::{library_profile_id, library_record_id},
        AutomationKind, OwnerLibraryCatalog, OwnerLibraryHistoryEntry, OwnerLibraryHistoryPage,
        OwnerLibraryHistoryPayloadState, OwnerLibraryHistoryQuery, OwnerLibraryPack,
        OwnerLibraryProfileReview, OwnerLibraryProfileReviewState, OwnerLibraryRecordOperation,
        OWNER_LIBRARY_HISTORY_MAX_BYTES, OWNER_LIBRARY_MAX_BYTES, OWNER_LIBRARY_MAX_CATALOG_BYTES,
    },
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const PACKS_KEY: &str = "behavior.profiles.packs";
pub(super) const ACTIVE_KEY: &str = "behavior.profiles.active";
pub(super) const TEMPLATES_KEY: &str = "behavior.templates.custom";
pub(super) const LIBRARY_METHOD: &str = "automation.library.apply";
pub(super) const RESULT_VERSIONS_BYTES: usize = OWNER_LIBRARY_MAX_BYTES - 256 * 1024;
pub(super) const SNAPSHOT_BYTES: usize = OWNER_LIBRARY_MAX_BYTES - 8 * 1024;

type AutomationLibrarySnapshotParts = (
    OwnerLibraryCatalog,
    String,
    Versioned<Value>,
    BTreeMap<String, u32>,
);

fn invalid() -> DatabaseError {
    DatabaseError::Invalid("automation library catalog is invalid".into())
}
pub(super) fn reserved_key(key: &str) -> bool {
    matches!(key, PACKS_KEY | ACTIVE_KEY | TEMPLATES_KEY)
}
pub(super) fn source_budget(value: &Value, byte_limit: usize) -> Result<(), DatabaseError> {
    let mut nodes = 0usize;
    let mut pending = vec![(value, 0usize)];
    while let Some((value, depth)) = pending.pop() {
        nodes += 1;
        if depth > 64 || nodes > 65_536 {
            return Err(DatabaseError::SnapshotTooLarge);
        }
        let children: Box<dyn Iterator<Item = &Value> + '_> = match value {
            Value::Object(values) => Box::new(values.values()),
            Value::Array(values) => Box::new(values.iter()),
            _ => continue,
        };
        for child in children {
            if nodes + pending.len() >= 65_536 {
                return Err(DatabaseError::SnapshotTooLarge);
            }
            pending.push((child, depth + 1));
        }
    }
    if serde_json::to_vec(value)?.len() > byte_limit {
        return Err(DatabaseError::SnapshotTooLarge);
    }
    Ok(())
}
pub(super) fn validate_catalog(catalog: &OwnerLibraryCatalog) -> Result<(), DatabaseError> {
    let mut profiles = BTreeSet::new();
    let mut owners = BTreeSet::new();
    for pack in &catalog.packs {
        if !library_profile_id(&pack.id)
            || pack.id == "default"
            || !profiles.insert(pack.id.as_str())
            || pack.name.trim().is_empty()
            || pack.name.chars().count() > 80
            || pack.description.chars().count() > 500
        {
            return Err(invalid());
        }
        for (kind, ids) in [("event", &pack.event_ids), ("action", &pack.action_ids)] {
            let mut seen = BTreeSet::new();
            for id in ids {
                if !library_record_id(id)
                    || !seen.insert(id.as_str())
                    || !owners.insert((kind, id.clone()))
                {
                    return Err(invalid());
                }
            }
        }
    }
    if catalog.active_id != "default" && !profiles.contains(catalog.active_id.as_str()) {
        return Err(invalid());
    }
    let mut templates = BTreeSet::new();
    for value in &catalog.templates {
        source_budget(value, OWNER_LIBRARY_MAX_CATALOG_BYTES)?;
        let parsed =
            crate::services::templates::parse_rule_template(value).map_err(|_| invalid())?;
        let id = value
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(invalid)?;
        if parsed.id != id || !templates.insert(id) {
            return Err(invalid());
        }
    }
    if serde_json::to_vec(catalog)?.len() > OWNER_LIBRARY_MAX_CATALOG_BYTES {
        return Err(DatabaseError::SnapshotTooLarge);
    }
    Ok(())
}
fn decode_catalog(raw: &str) -> Result<OwnerLibraryCatalog, DatabaseError> {
    if raw.len() > OWNER_LIBRARY_MAX_CATALOG_BYTES {
        return Err(DatabaseError::SnapshotTooLarge);
    }
    let catalog: OwnerLibraryCatalog = serde_json::from_str(raw)?;
    validate_catalog(&catalog)?;
    Ok(catalog)
}
fn legacy_catalog(values: &BTreeMap<String, String>) -> Result<OwnerLibraryCatalog, DatabaseError> {
    let nonempty = |key| {
        values
            .get(key)
            .map(String::as_str)
            .filter(|value| !value.trim().is_empty())
    };
    let packs: Vec<OwnerLibraryPack> = nonempty(PACKS_KEY)
        .map(serde_json::from_str)
        .transpose()?
        .unwrap_or_default();
    let templates = if let Some(raw) = nonempty(TEMPLATES_KEY) {
        match serde_json::from_str::<Value>(raw)? {
            Value::Array(values) => values,
            value @ Value::Object(_) if value.get("templateVersion").is_some() => vec![value],
            Value::Object(mut object) if object.len() == 1 && object.contains_key("templates") => {
                object
                    .remove("templates")
                    .and_then(|value| value.as_array().cloned())
                    .ok_or_else(invalid)?
            }
            _ => return Err(invalid()),
        }
    } else {
        Vec::new()
    };
    let mut catalog = OwnerLibraryCatalog {
        packs,
        active_id: nonempty(ACTIVE_KEY).unwrap_or("default").trim().into(),
        templates,
    };
    resolve_legacy_membership_ambiguity(&mut catalog);
    validate_catalog(&catalog)?;
    Ok(catalog)
}
/// Legacy browser state never enforced cross-pack ownership. Ambiguous records
/// migrate conservatively to Default (no pack) rather than inventing an owner.
fn resolve_legacy_membership_ambiguity(catalog: &mut OwnerLibraryCatalog) {
    let mut counts = BTreeMap::<(String, String), usize>::new();
    for pack in &catalog.packs {
        for (kind, ids) in [("event", &pack.event_ids), ("action", &pack.action_ids)] {
            for id in ids {
                *counts.entry((kind.to_owned(), id.clone())).or_default() += 1;
            }
        }
    }
    let ambiguous: BTreeSet<_> = counts
        .into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|(key, _)| key)
        .collect();
    if ambiguous.is_empty() {
        return;
    }
    for pack in &mut catalog.packs {
        pack.event_ids
            .retain(|id| !ambiguous.contains(&("event".to_owned(), id.clone())));
        pack.action_ids
            .retain(|id| !ambiguous.contains(&("action".to_owned(), id.clone())));
    }
}
fn legacy_values(database: &DatabaseManager) -> Result<BTreeMap<String, String>, DatabaseError> {
    let mut db = database.open(&database.points_path())?;
    let tx = db.transaction()?;
    let mut result = BTreeMap::new();
    {
        let mut statement = tx.prepare("SELECT key,CASE WHEN length(CAST(value AS BLOB))<=4194304 THEN value ELSE NULL END FROM app_state WHERE key IN ('behavior.profiles.packs','behavior.profiles.active','behavior.templates.custom')")?;
        let mut rows = statement.query([])?;
        let mut bytes = 0usize;
        while let Some(row) = rows.next()? {
            let raw: Option<String> = row.get(1)?;
            let raw = raw.ok_or(DatabaseError::SnapshotTooLarge)?;
            bytes = bytes.saturating_add(raw.len());
            if bytes > OWNER_LIBRARY_MAX_CATALOG_BYTES {
                return Err(DatabaseError::SnapshotTooLarge);
            }
            result.insert(row.get(0)?, raw);
        }
    }
    tx.commit()?;
    Ok(result)
}
fn initialized(db: &Connection) -> Result<bool, DatabaseError> {
    let marker: Option<i64> = db
        .query_row(
            "SELECT version FROM automation_library_migration WHERE id=1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let exists: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM automation_library_catalog WHERE id=1)",
        [],
        |row| row.get(0),
    )?;
    match (marker, exists) {
        (None, false) => Ok(false),
        (Some(1), true) => Ok(true),
        _ => Err(invalid()),
    }
}
pub(super) fn catalog_on(db: &Connection) -> Result<(OwnerLibraryCatalog, i64), DatabaseError> {
    if !initialized(db)? {
        return Err(invalid());
    }
    let (revision,raw):(i64,Option<String>) = db.query_row("SELECT revision,CASE WHEN length(CAST(catalog_json AS BLOB))<=4194304 THEN catalog_json ELSE NULL END FROM automation_library_catalog WHERE id=1",[],|row|Ok((row.get(0)?,row.get(1)?)))?;
    if revision < 0 {
        return Err(invalid());
    }
    validate_runtime_version(db)?;
    Ok((
        decode_catalog(&raw.ok_or(DatabaseError::SnapshotTooLarge)?)?,
        revision,
    ))
}
/// This scope carries no behavior authority. It must match its own canonical
/// singleton instead of acquiring fictitious Owner provenance.
pub(super) fn validate_runtime_version(db: &Connection) -> Result<(), DatabaseError> {
    let catalog: Option<i64> = db
        .query_row(
            "SELECT revision FROM automation_library_catalog WHERE id=1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let version: Option<(i64,i64)> = db.query_row("SELECT revision,deleted FROM control_resource_versions WHERE kind='automation' AND scope='library' AND resource_id='catalog'",[],|row|Ok((row.get(0)?,row.get(1)?))).optional()?;
    let marker: Option<i64> = db
        .query_row(
            "SELECT version FROM automation_library_migration WHERE id=1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    match (catalog, version, marker) {
        (None, None, None) | (Some(0), None, Some(1)) => Ok(()),
        (Some(catalog), Some((version, 0)), Some(1)) if catalog > 0 && catalog == version => Ok(()),
        _ => Err(invalid()),
    }
}
fn profile_generation_error() -> DatabaseError {
    DatabaseError::Invalid("automation profile generation state is invalid".into())
}

fn profile_generations_reconciled_on(db: &Connection) -> Result<bool, DatabaseError> {
    let marker: Option<i64> = db
        .query_row(
            "SELECT version FROM automation_library_generation_migration WHERE id=1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    match marker {
        None => Ok(false),
        Some(1) => Ok(true),
        _ => Err(profile_generation_error()),
    }
}

/// Activate a profile id without forgetting earlier tombstones. Existing live
/// profiles keep their generation; recreating a deleted id advances it.
pub(super) fn activate_profile_generation_on(
    db: &Connection,
    profile_id: &str,
) -> Result<i64, DatabaseError> {
    if profile_id == "default" {
        return Ok(1);
    }
    let at = super::util::now();
    let existing: Option<(i64, i64)> = db
        .query_row(
            "SELECT generation,deleted FROM automation_profile_generations WHERE profile_id=?1",
            [profile_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    match existing {
        None => {
            db.execute("INSERT INTO automation_profile_generations(profile_id,generation,deleted,created_at,updated_at) VALUES (?1,1,0,?2,?2)",params![profile_id,at])?;
            Ok(1)
        }
        Some((generation, 0)) if generation > 0 => Ok(generation),
        Some((generation, 1)) if generation > 0 => {
            let next = generation
                .checked_add(1)
                .ok_or_else(profile_generation_error)?;
            db.execute("UPDATE automation_profile_generations SET generation=?2,deleted=0,updated_at=?3 WHERE profile_id=?1",params![profile_id,next,at])?;
            Ok(next)
        }
        _ => Err(profile_generation_error()),
    }
}

/// Reconcile generations with a catalog write. Compatibility catalog writes
/// can create, omit, or resurrect profiles without using a typed mutation, so
/// generation ownership must be derived inside the same transaction here.
pub(super) fn sync_profile_generations_on(
    db: &Connection,
    catalog: &OwnerLibraryCatalog,
) -> Result<(), DatabaseError> {
    let desired: BTreeSet<&str> = catalog.packs.iter().map(|pack| pack.id.as_str()).collect();
    for id in &desired {
        activate_profile_generation_on(db, id)?;
    }
    let mut statement =
        db.prepare("SELECT profile_id FROM automation_profile_generations WHERE deleted=0")?;
    let mut rows = statement.query([])?;
    let mut live = Vec::new();
    while let Some(row) = rows.next()? {
        live.push(row.get::<_, String>(0)?);
    }
    drop(rows);
    drop(statement);
    let at = super::util::now();
    for id in live {
        if !desired.contains(id.as_str()) {
            db.execute("UPDATE automation_profile_generations SET deleted=1,updated_at=?2 WHERE profile_id=?1",params![id,at])?;
        }
    }
    Ok(())
}

fn profile_generations_on(db: &Connection) -> Result<BTreeMap<String, u32>, DatabaseError> {
    let mut generations = BTreeMap::from([("default".to_owned(), 1u32)]);
    let mut statement = db.prepare(
        "SELECT profile_id,generation FROM automation_profile_generations WHERE deleted=0",
    )?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        let generation: i64 = row.get(1)?;
        if !library_profile_id(&id) || generation <= 0 || generation > i64::from(u32::MAX) {
            return Err(history_invalid());
        }
        generations.insert(
            id,
            u32::try_from(generation).map_err(|_| history_invalid())?,
        );
    }
    Ok(generations)
}

pub(super) fn profile_generation_on(
    db: &Connection,
    profile_id: &str,
) -> Result<i64, DatabaseError> {
    if profile_id == "default" {
        return Ok(1);
    }
    let generation: Option<i64> = db
        .query_row(
            "SELECT generation FROM automation_profile_generations WHERE profile_id=?1",
            [profile_id],
            |row| row.get(0),
        )
        .optional()?;
    generation
        .filter(|generation| *generation > 0)
        .ok_or_else(profile_generation_error)
}

pub(super) fn profile_review_watermark_on(
    db: &Connection,
    host_id: &str,
    profile_id: &str,
    generation: i64,
) -> Result<i64, DatabaseError> {
    Ok(db
        .query_row(
            "SELECT reviewed_history_id FROM automation_profile_review_watermarks
             WHERE host_id=?1 AND profile_id=?2 AND profile_generation=?3",
            params![host_id, profile_id, generation],
            |row| row.get(0),
        )
        .optional()?
        .unwrap_or(0))
}

pub(super) fn write_catalog_on(
    db: &Connection,
    catalog: &OwnerLibraryCatalog,
    before: i64,
) -> Result<ResourceVersion, DatabaseError> {
    validate_catalog(catalog)?;
    sync_profile_generations_on(db, catalog)?;
    let next = before.checked_add(1).ok_or_else(invalid)?;
    let at = super::util::now();
    if db.execute("UPDATE automation_library_catalog SET revision=?2,catalog_json=?3,updated_at=?4 WHERE id=1 AND revision=?1",params![before,next,serde_json::to_string(catalog)?,at])? != 1 { return Err(invalid()); }
    db.execute("INSERT INTO control_resource_versions(kind,scope,resource_id,revision,deleted) VALUES ('automation','library','catalog',?1,0) ON CONFLICT(kind,scope,resource_id) DO UPDATE SET revision=excluded.revision,deleted=0",[next])?;
    db.execute("INSERT INTO control_resource_outbox(kind,scope,resource_id,revision,change,committed_at) VALUES ('automation','library','catalog',?1,'library-updated',?2)",params![next,at])?;
    Ok(ResourceVersion {
        kind: ResourceKind::Automation,
        scope: "library".into(),
        id: "catalog".into(),
        revision: next.to_string(),
    })
}
fn projection(catalog: &OwnerLibraryCatalog, key: &str) -> Result<String, DatabaseError> {
    Ok(match key {
        PACKS_KEY => serde_json::to_string(&catalog.packs)?,
        ACTIVE_KEY => catalog.active_id.clone(),
        TEMPLATES_KEY => serde_json::to_string(&catalog.templates)?,
        _ => return Err(invalid()),
    })
}
fn history_invalid() -> DatabaseError {
    DatabaseError::Invalid("automation profile history projection is invalid".into())
}

fn history_enum<T>(raw: &str) -> Result<T, DatabaseError>
where
    T: serde::de::DeserializeOwned,
{
    serde_json::from_value(Value::String(raw.to_owned())).map_err(DatabaseError::Json)
}

fn history_payload(
    state: OwnerLibraryHistoryPayloadState,
    raw: Option<String>,
    digest: Option<String>,
) -> Result<(Option<Value>, Option<String>), DatabaseError> {
    let valid_digest = digest
        .as_deref()
        .is_none_or(crate::control::owner_library::library_hash);
    if !valid_digest {
        return Err(DatabaseError::Invalid("history digest shape".into()));
    }
    match state {
        OwnerLibraryHistoryPayloadState::None => {
            if raw.is_some() || digest.is_some() {
                return Err(DatabaseError::Invalid("history none payload shape".into()));
            }
            Ok((None, None))
        }
        OwnerLibraryHistoryPayloadState::Full => {
            let raw =
                raw.ok_or_else(|| DatabaseError::Invalid("history full payload missing".into()))?;
            let digest = digest
                .ok_or_else(|| DatabaseError::Invalid("history full digest missing".into()))?;
            if raw.len() > 64 * 1024 {
                return Err(DatabaseError::SnapshotTooLarge);
            }
            Ok((Some(serde_json::from_str(&raw)?), Some(digest)))
        }
        OwnerLibraryHistoryPayloadState::Digest | OwnerLibraryHistoryPayloadState::Redacted => {
            if raw.is_some() {
                return Err(DatabaseError::Invalid(
                    "history digest payload shape".into(),
                ));
            }
            Ok((
                None,
                Some(
                    digest
                        .ok_or_else(|| DatabaseError::Invalid("history digest missing".into()))?,
                ),
            ))
        }
    }
}

fn history_page_budget(
    items: &mut Vec<OwnerLibraryHistoryEntry>,
    bytes: &mut usize,
    entry: OwnerLibraryHistoryEntry,
) -> Result<bool, DatabaseError> {
    let entry_bytes = serde_json::to_vec(&entry)?.len().saturating_add(1);
    if bytes.saturating_add(entry_bytes) > OWNER_LIBRARY_HISTORY_MAX_BYTES && !items.is_empty() {
        return Ok(false);
    }
    *bytes = bytes.saturating_add(entry_bytes);
    items.push(entry);
    Ok(true)
}

/// One net inverse reset target derived from the unreviewed projection. This
/// is not execution authority: execution rechecks the live row and revision in
/// the same write transaction before mutating it.
pub(crate) struct ProfileResetTarget {
    pub(crate) kind: AutomationKind,
    pub(crate) id: String,
    pub(crate) before_record: Option<Value>,
    pub(crate) before_owner: Option<String>,
    pub(crate) before_unavailable: bool,
    pub(crate) last_after_owner: Option<String>,
    pub(crate) last_record_revision: i64,
    pub(crate) last_history_id: i64,
}

#[derive(Default)]
struct ResetAccumulation {
    before_state: Option<OwnerLibraryHistoryPayloadState>,
    before_record: Option<Value>,
    before_digest: Option<String>,
    before_owner: Option<String>,
    after_state: Option<OwnerLibraryHistoryPayloadState>,
    after_record: Option<Value>,
    after_digest: Option<String>,
    after_owner: Option<String>,
    last_record_revision: i64,
    last_history_id: i64,
}

fn reset_owner_valid(owner: &Option<String>, exists: bool) -> bool {
    owner.as_deref().is_some_and(library_profile_id) == exists
}

fn reset_payload_same(
    left_state: &OwnerLibraryHistoryPayloadState,
    left_record: &Option<Value>,
    left_digest: &Option<String>,
    right_state: &OwnerLibraryHistoryPayloadState,
    right_record: &Option<Value>,
    right_digest: &Option<String>,
) -> bool {
    if left_state != right_state {
        return false;
    }
    match left_state {
        OwnerLibraryHistoryPayloadState::None => true,
        OwnerLibraryHistoryPayloadState::Full => left_record == right_record,
        OwnerLibraryHistoryPayloadState::Digest | OwnerLibraryHistoryPayloadState::Redacted => {
            left_digest == right_digest
        }
    }
}

/// Derives deterministic inverse targets for rows after the scoped review
/// watermark. Rows are consumed oldest-first so each record's first before
/// image and last after image form its net transition.
pub(crate) fn profile_reset_targets_on(
    db: &Connection,
    input: &OwnerLibraryProfileReview,
    filter_kind: Option<AutomationKind>,
    filter_id: Option<&str>,
) -> Result<Vec<ProfileResetTarget>, DatabaseError> {
    let generation: Option<i64> = db
        .query_row(
            "SELECT generation FROM automation_profile_generations WHERE profile_id=?1",
            params![input.profile_id],
            |row| row.get(0),
        )
        .optional()?;
    let generation = generation.ok_or(DatabaseError::NotFound)?;
    if generation != i64::from(input.profile_generation) {
        return Err(DatabaseError::Invalid(
            "stale automation profile generation".into(),
        ));
    }
    let watermark = profile_review_watermark_on(db, &input.host_id, &input.profile_id, generation)?;
    let mut statement = db.prepare(
        "SELECT history_id,record_kind,record_id,
                before_payload_state,before_json,before_digest,before_owner_profile_id,
                after_payload_state,after_json,after_digest,after_owner_profile_id,record_revision
         FROM automation_profile_history
         WHERE host_id=?1 AND profile_id=?2 AND profile_generation=?3 AND history_id>?4
         ORDER BY history_id ASC",
    )?;
    let mut rows = statement.query(params![
        input.host_id,
        input.profile_id,
        generation,
        watermark
    ])?;
    let mut targets: BTreeMap<(AutomationKind, String), ResetAccumulation> = BTreeMap::new();
    while let Some(row) = rows.next()? {
        let kind = match row.get::<_, String>(1)?.as_str() {
            "action" => AutomationKind::Action,
            "event" => AutomationKind::Event,
            _ => return Err(history_invalid()),
        };
        let id: String = row.get(2)?;
        if !library_record_id(&id) {
            return Err(history_invalid());
        }
        if filter_kind.is_some_and(|filter_kind| filter_kind != kind)
            || filter_id.is_some_and(|filter_id| filter_id != id)
        {
            continue;
        }
        let before_state: OwnerLibraryHistoryPayloadState =
            history_enum(&row.get::<_, String>(3)?)?;
        let after_state: OwnerLibraryHistoryPayloadState = history_enum(&row.get::<_, String>(7)?)?;
        let (before_record, before_digest) = history_payload(
            before_state,
            row.get::<_, Option<String>>(4)?,
            row.get::<_, Option<String>>(5)?,
        )?;
        let (after_record, after_digest) = history_payload(
            after_state,
            row.get::<_, Option<String>>(8)?,
            row.get::<_, Option<String>>(9)?,
        )?;
        let before_owner: Option<String> = row.get(6)?;
        let after_owner: Option<String> = row.get(10)?;
        if !reset_owner_valid(
            &before_owner,
            before_state != OwnerLibraryHistoryPayloadState::None,
        ) || !reset_owner_valid(
            &after_owner,
            after_state != OwnerLibraryHistoryPayloadState::None,
        ) {
            return Err(history_invalid());
        }
        let history_id: i64 = row.get(0)?;
        let record_revision: i64 = row.get(11)?;
        let accumulation = targets
            .entry((kind, id))
            .or_insert_with(|| ResetAccumulation {
                before_state: Some(before_state),
                before_record,
                before_digest,
                before_owner,
                ..ResetAccumulation::default()
            });
        accumulation.after_state = Some(after_state);
        accumulation.after_record = after_record;
        accumulation.after_digest = after_digest;
        accumulation.after_owner = after_owner;
        accumulation.last_record_revision = record_revision;
        accumulation.last_history_id = history_id;
    }

    let mut result = Vec::new();
    for ((kind, id), accumulation) in targets {
        let before_state = accumulation.before_state.ok_or_else(history_invalid)?;
        let after_state = accumulation.after_state.ok_or_else(history_invalid)?;
        let changed = before_state != after_state
            || accumulation.before_owner != accumulation.after_owner
            || !reset_payload_same(
                &before_state,
                &accumulation.before_record,
                &accumulation.before_digest,
                &after_state,
                &accumulation.after_record,
                &accumulation.after_digest,
            );
        if changed {
            result.push(ProfileResetTarget {
                kind,
                id,
                before_unavailable: matches!(
                    before_state,
                    OwnerLibraryHistoryPayloadState::Digest
                        | OwnerLibraryHistoryPayloadState::Redacted
                ),
                before_record: accumulation.before_record,
                before_owner: accumulation.before_owner,
                last_after_owner: accumulation.after_owner,
                last_record_revision: accumulation.last_record_revision,
                last_history_id: accumulation.last_history_id,
            });
        }
    }
    Ok(result)
}

impl DatabaseManager {
    pub(crate) fn ensure_automation_library(&self) -> Result<(), DatabaseError> {
        let needs_generation_repair = {
            let mut db = self.open(&self.automation_path())?;
            let tx = db.transaction()?;
            let ready = initialized(&tx)?;
            validate_runtime_version(&tx)?;
            let needs_generation_repair = ready && !profile_generations_reconciled_on(&tx)?;
            tx.commit()?;
            if ready && !needs_generation_repair {
                return Ok(());
            }
            needs_generation_repair
        };
        // Close the read snapshot before taking the other database's writer.
        // The source remains untouched, so either side of a crash can retry.
        let catalog = if needs_generation_repair {
            None
        } else {
            let values = legacy_values(self)?;
            Some(legacy_catalog(&values)?)
        };
        let mut db = self.open(&self.automation_path())?;
        crate::db::sqlite::apply_synchronous(&db)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if !initialized(&tx)? {
            let catalog = catalog.as_ref().ok_or_else(invalid)?;
            let version: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM control_resource_versions WHERE kind='automation' AND scope='library')",[],|row|row.get(0))?;
            if version {
                return Err(invalid());
            }
            tx.execute("INSERT INTO automation_library_catalog(id,revision,catalog_json,updated_at) VALUES (1,0,?1,?2)",params![serde_json::to_string(catalog)?,super::util::now()])?;
            tx.execute(
                "INSERT INTO automation_library_migration(id,version) VALUES (1,1)",
                [],
            )?;
            sync_profile_generations_on(&tx, catalog)?;
            tx.execute(
                "INSERT INTO automation_library_generation_migration(id,version) VALUES (1,1)",
                [],
            )?;
        } else if !profile_generations_reconciled_on(&tx)? {
            // Databases initialized before profile generations existed never
            // received their backfill. Reconcile from the canonical catalog in
            // one transaction; this metadata repair does not rewrite records
            // or advance the catalog revision.
            let (catalog, _) = catalog_on(&tx)?;
            sync_profile_generations_on(&tx, &catalog)?;
            tx.execute(
                "INSERT INTO automation_library_generation_migration(id,version) VALUES (1,1)",
                [],
            )?;
        }
        catalog_on(&tx)?;
        tx.commit()?;
        Ok(())
    }
    pub(crate) fn automation_library_exists(&self) -> Result<bool, DatabaseError> {
        let mut db = self.open(&self.automation_path())?;
        let tx = db.transaction()?;
        let result = initialized(&tx)?;
        validate_runtime_version(&tx)?;
        tx.commit()?;
        Ok(result)
    }
    pub(crate) fn automation_library_legacy_exists(&self) -> Result<bool, DatabaseError> {
        let db = self.open(&self.points_path())?;
        Ok(db.query_row("SELECT EXISTS(SELECT 1 FROM app_state WHERE key IN ('behavior.profiles.packs','behavior.profiles.active','behavior.templates.custom'))", [], |row|row.get(0))?)
    }
    pub(crate) fn automation_library_legacy_state(
        &self,
    ) -> Result<BTreeMap<String, String>, DatabaseError> {
        self.ensure_automation_library()?;
        let mut db = self.open(&self.automation_path())?;
        let tx = db.transaction()?;
        let (catalog, _) = catalog_on(&tx)?;
        let mut values = BTreeMap::new();
        for key in [PACKS_KEY, ACTIVE_KEY, TEMPLATES_KEY] {
            values.insert(key.to_owned(), projection(&catalog, key)?);
        }
        tx.commit()?;
        Ok(values)
    }
    /// Monotonic write counter of the automation library (see the schema triggers).
    #[cfg(any(test, feature = "cloud-auth"))]
    pub(crate) fn automation_library_version(&self) -> Result<i64, DatabaseError> {
        let db = self.open(&self.automation_path())?;
        Ok(db.query_row(
            "SELECT version FROM automation_library_version WHERE id = 1",
            [],
            |row| row.get(0),
        )?)
    }

    /// Reads the automation-library sync base, migrating the legacy PointsDB
    /// app-state value once when no automation-database value exists. The raw
    /// JSON is deliberately not interpreted here: the control layer owns its
    /// schema, while this boundary owns placement and bounded storage.
    #[cfg(any(test, feature = "cloud-auth"))]
    pub(crate) fn automation_library_sync_state_load_or_migrate(
        &self,
        legacy_key: &str,
    ) -> Result<Option<String>, DatabaseError> {
        {
            let db = self.open(&self.automation_path())?;
            let stored: Option<String> = db
                .query_row(
                    "SELECT base_json FROM automation_library_sync_state WHERE id=1",
                    [],
                    |row| row.get(0),
                )
                .optional()?;
            if stored.is_some() {
                return Ok(stored);
            }
        }
        let legacy: Option<String> = {
            let db = self.open(&self.points_path())?;
            db.query_row(
                "SELECT value FROM app_state WHERE key=?1",
                [legacy_key],
                |row| row.get(0),
            )
            .optional()?
        };
        let Some(legacy) = legacy else {
            return Ok(None);
        };
        if legacy.len() > OWNER_LIBRARY_MAX_BYTES {
            return Err(DatabaseError::SnapshotTooLarge);
        }
        let mut db = self.open(&self.automation_path())?;
        crate::db::sqlite::apply_synchronous(&db)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT OR IGNORE INTO automation_library_sync_state(id,base_json,updated_at)
             VALUES (1,?1,?2)",
            params![legacy, super::util::now()],
        )?;
        let stored = tx
            .query_row(
                "SELECT base_json FROM automation_library_sync_state WHERE id=1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        tx.commit()?;
        Ok(stored)
    }

    /// Advances the sync base only while the automation library is still at
    /// the exact write counter the pass committed. A concurrent local write
    /// therefore never becomes part of the agreed base by accident. Returning
    /// `false` is a fence miss, not corruption; the next sync pass recomputes
    /// from the older base.
    #[cfg(any(test, feature = "cloud-auth"))]
    pub(crate) fn automation_library_sync_state_advance(
        &self,
        expected_library_version: i64,
        base_json: &str,
    ) -> Result<bool, DatabaseError> {
        if expected_library_version < 0 {
            return Err(DatabaseError::Invalid(
                "automation library sync fence is invalid".into(),
            ));
        }
        if base_json.is_empty() || base_json.len() > OWNER_LIBRARY_MAX_BYTES {
            return Err(DatabaseError::SnapshotTooLarge);
        }
        let mut db = self.open(&self.automation_path())?;
        crate::db::sqlite::apply_synchronous(&db)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: i64 = tx.query_row(
            "SELECT version FROM automation_library_version WHERE id=1",
            [],
            |row| row.get(0),
        )?;
        if version != expected_library_version {
            return Ok(false);
        }
        tx.execute(
            "INSERT INTO automation_library_sync_state(id,base_json,updated_at)
             VALUES (1,?1,?2)
             ON CONFLICT(id) DO UPDATE SET base_json=excluded.base_json,updated_at=excluded.updated_at",
            params![base_json, super::util::now()],
        )?;
        tx.commit()?;
        Ok(true)
    }

    pub(crate) fn automation_library_snapshot(
        &self,
    ) -> Result<AutomationLibrarySnapshotParts, DatabaseError> {
        self.ensure_automation_library()?;
        let mut db = self.open(&self.automation_path())?;
        let tx = db.transaction()?;
        let (catalog, revision) = catalog_on(&tx)?;
        let generations = profile_generations_on(&tx)?;
        let definitions = super::behavior::library::snapshot_on(&tx)?;
        if serde_json::to_vec(&json!({"catalog":catalog,"revision":revision.to_string(),"definitions":definitions.value,"resourceVersions":definitions.resource_versions}))?.len() > SNAPSHOT_BYTES { return Err(DatabaseError::SnapshotTooLarge); }
        tx.commit()?;
        Ok((catalog, revision.to_string(), definitions, generations))
    }

    /// Sync merge input and its monotonic fence from one read transaction.
    /// Keeping these together avoids treating a write that was already part of
    /// the merge input as a concurrent write during commit.
    #[cfg(feature = "cloud-auth")]
    pub(crate) fn automation_library_sync_snapshot(
        &self,
    ) -> Result<(OwnerLibraryCatalog, String, Versioned<Value>, i64), DatabaseError> {
        self.ensure_automation_library()?;
        let mut db = self.open(&self.automation_path())?;
        let tx = db.transaction()?;
        let (catalog, revision) = catalog_on(&tx)?;
        let definitions = super::behavior::library::snapshot_on(&tx)?;
        let local_version: i64 = tx.query_row(
            "SELECT version FROM automation_library_version WHERE id=1",
            [],
            |row| row.get(0),
        )?;
        tx.commit()?;
        Ok((catalog, revision.to_string(), definitions, local_version))
    }
    /// Advances the scoped review watermark to the newest currently projected
    /// history row. This is metadata-only; it never rewrites automation records.
    pub(crate) fn automation_profile_mark_reviewed(
        &self,
        input: &OwnerLibraryProfileReview,
    ) -> Result<OwnerLibraryProfileReviewState, DatabaseError> {
        crate::control::owner_library::validate_owner_library_profile_review(input)
            .map_err(|_| history_invalid())?;
        self.ensure_automation_library()?;
        let mut db = self.open(&self.automation_path())?;
        crate::db::sqlite::apply_synchronous(&db)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let generation: Option<i64> = tx
            .query_row(
                "SELECT generation FROM automation_profile_generations WHERE profile_id=?1",
                params![input.profile_id],
                |row| row.get(0),
            )
            .optional()?;
        let Some(generation) = generation else {
            return Err(DatabaseError::NotFound);
        };
        if generation != i64::from(input.profile_generation) {
            return Err(DatabaseError::Invalid(
                "stale automation profile generation".into(),
            ));
        }
        let newest: i64 = tx.query_row(
            "SELECT coalesce(max(history_id),0) FROM automation_profile_history
             WHERE host_id=?1 AND profile_id=?2 AND profile_generation=?3",
            params![input.host_id, input.profile_id, generation],
            |row| row.get(0),
        )?;
        let current =
            profile_review_watermark_on(&tx, &input.host_id, &input.profile_id, generation)?;
        if newest < current {
            return Err(history_invalid());
        }
        let updated_at = super::util::now();
        tx.execute(
            "INSERT INTO automation_profile_review_watermarks(
                host_id,profile_id,profile_generation,reviewed_history_id,updated_at
             ) VALUES (?1,?2,?3,?4,?5)
             ON CONFLICT(host_id,profile_id,profile_generation) DO UPDATE SET
                reviewed_history_id=excluded.reviewed_history_id,
                updated_at=excluded.updated_at",
            params![
                input.host_id,
                input.profile_id,
                generation,
                newest,
                updated_at
            ],
        )?;
        tx.commit()?;
        Ok(OwnerLibraryProfileReviewState {
            host_id: input.host_id.clone(),
            profile_id: input.profile_id.clone(),
            profile_generation: input.profile_generation,
            reviewed_history_id: newest.to_string(),
            updated_at,
        })
    }

    /// Reads one bounded newest-first page of the transactional per-profile
    /// projection. The exact generation is part of the scope; rows from a
    /// tombstoned generation are never mixed into a recreated profile.
    pub(crate) fn automation_profile_history_page(
        &self,
        input: &OwnerLibraryHistoryQuery,
    ) -> Result<OwnerLibraryHistoryPage, DatabaseError> {
        crate::control::owner_library::validate_owner_library_history_query(input)
            .map_err(|_| history_invalid())?;
        self.ensure_automation_library()?;
        let mut db = self.open(&self.automation_path())?;
        let tx = db.transaction()?;
        let generation: Option<i64> = tx
            .query_row(
                "SELECT generation FROM automation_profile_generations WHERE profile_id=?1",
                params![input.profile_id],
                |row| row.get(0),
            )
            .optional()?;
        let empty = |truncated| {
            Ok(OwnerLibraryHistoryPage {
                host_id: input.host_id.clone(),
                profile_id: input.profile_id.clone(),
                profile_generation: input.profile_generation,
                reviewed_history_id: "0".into(),
                items: Vec::new(),
                next_before: None,
                truncated,
            })
        };
        let Some(generation) = generation else {
            tx.commit()?;
            return empty(false);
        };
        if generation != i64::from(input.profile_generation) {
            return Err(DatabaseError::Invalid(
                "stale automation profile generation".into(),
            ));
        }
        let reviewed_history_id =
            profile_review_watermark_on(&tx, &input.host_id, &input.profile_id, generation)?;
        let before = input
            .before
            .as_deref()
            .map(|value| value.parse::<i64>())
            .transpose()
            .map_err(|_| history_invalid())?
            .unwrap_or(i64::MAX);
        let limit = i64::from(input.limit) + 1;
        let mut statement = tx.prepare(
            "SELECT history_id,command_id,library_revision,group_id,parent_operation,operation,
                    profile_generation,record_kind,record_id,record_revision,
                    before_owner_profile_id,after_owner_profile_id,
                    before_payload_state,before_json,before_digest,
                    after_payload_state,after_json,after_digest,
                    actor_principal_id,actor_session_id,created_at
             FROM automation_profile_history
             WHERE host_id=?1 AND profile_id=?2 AND profile_generation=?3 AND history_id<?4
             ORDER BY history_id DESC LIMIT ?5",
        )?;
        let mut rows = statement.query(params![
            input.host_id,
            input.profile_id,
            generation,
            before,
            limit
        ])?;
        let mut raw_entries = Vec::new();
        while let Some(row) = rows.next()? {
            let before_state: OwnerLibraryHistoryPayloadState =
                history_enum(&row.get::<_, String>(12)?)?;
            let after_state: OwnerLibraryHistoryPayloadState =
                history_enum(&row.get::<_, String>(15)?)?;
            let (before_payload, before_digest) = history_payload(
                before_state,
                row.get::<_, Option<String>>(13)?,
                row.get::<_, Option<String>>(14)?,
            )?;
            let (after_payload, after_digest) = history_payload(
                after_state,
                row.get::<_, Option<String>>(16)?,
                row.get::<_, Option<String>>(17)?,
            )?;
            let history_id: i64 = row.get(0)?;
            let library_revision: i64 = row.get(2)?;
            let record_revision: i64 = row.get(9)?;
            let profile_generation: i64 = row.get(6)?;
            let created_at: i64 = row.get(20)?;
            let before_owner: Option<String> = row.get(10)?;
            let after_owner: Option<String> = row.get(11)?;
            if history_id <= 0
                || library_revision < 0
                || record_revision <= 0
                || profile_generation != generation
                || !(0..=9_007_199_254_740_991).contains(&created_at)
            {
                return Err(DatabaseError::Invalid("history row numeric shape".into()));
            }
            raw_entries.push(OwnerLibraryHistoryEntry {
                history_id: history_id.to_string(),
                host_id: input.host_id.clone(),
                command_id: row.get(1)?,
                library_revision: library_revision.to_string(),
                group_id: row.get(3)?,
                parent_operation: history_enum(&row.get::<_, String>(4)?)?,
                operation: history_enum::<OwnerLibraryRecordOperation>(&row.get::<_, String>(5)?)?,
                profile_id: input.profile_id.clone(),
                profile_generation: input.profile_generation,
                record_kind: history_enum(&row.get::<_, String>(7)?)?,
                record_id: row.get(8)?,
                record_revision: record_revision.to_string(),
                before_owner_profile_id: before_owner,
                after_owner_profile_id: after_owner,
                before_payload_state: before_state,
                before: before_payload,
                before_digest,
                after_payload_state: after_state,
                after: after_payload,
                after_digest,
                actor_principal_id: row.get(18)?,
                actor_session_id: row.get(19)?,
                created_at,
            });
        }
        drop(rows);
        drop(statement);
        let requested = usize::try_from(input.limit).map_err(|_| history_invalid())?;
        let mut truncated = false;
        let mut more = raw_entries.len() > requested;
        raw_entries.truncate(requested);
        let mut items = Vec::new();
        let mut bytes = 128usize;
        for entry in raw_entries {
            if !history_page_budget(&mut items, &mut bytes, entry)? {
                truncated = true;
                more = true;
                break;
            }
        }
        let next_before = more
            .then(|| items.last().map(|entry| entry.history_id.clone()))
            .flatten();
        let page = OwnerLibraryHistoryPage {
            host_id: input.host_id.clone(),
            profile_id: input.profile_id.clone(),
            profile_generation: input.profile_generation,
            reviewed_history_id: reviewed_history_id.to_string(),
            items,
            next_before,
            truncated,
        };
        if serde_json::to_vec(&page)?.len() > OWNER_LIBRARY_HISTORY_MAX_BYTES {
            return Err(DatabaseError::SnapshotTooLarge);
        }
        tx.commit()?;
        Ok(page)
    }

    /// Checks a catalog against the same rules a write applies, without writing it.
    #[cfg(feature = "cloud-auth")]
    pub(crate) fn check_automation_catalog(
        &self,
        catalog: &OwnerLibraryCatalog,
    ) -> Result<(), DatabaseError> {
        validate_catalog(catalog)
    }

    #[cfg(test)]
    pub(crate) fn automation_library_legacy_get(
        &self,
        key: &str,
    ) -> Result<Option<String>, DatabaseError> {
        if !reserved_key(key) {
            return Ok(None);
        }
        self.ensure_automation_library()?;
        let mut db = self.open(&self.automation_path())?;
        let tx = db.transaction()?;
        let (catalog, _) = catalog_on(&tx)?;
        let value = projection(&catalog, key)?;
        tx.commit()?;
        Ok(Some(value))
    }
    pub(crate) fn automation_library_legacy_set(
        &self,
        host: &str,
        key: &str,
        value: &str,
    ) -> Result<(), DatabaseError> {
        if !reserved_key(key) {
            return Err(invalid());
        }
        if value.len() > OWNER_LIBRARY_MAX_CATALOG_BYTES {
            return Err(DatabaseError::SnapshotTooLarge);
        }
        self.ensure_automation_library()?;
        let mut db = self.open(&self.automation_path())?;
        crate::db::sqlite::apply_synchronous(&db)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if super::owner_adoption::has_pending(&tx, host)?
            || super::owner_approval::has_pending(&tx, host)?
            || super::owner_definition::has_pending(&tx, host)?
            || super::owner_library::has_pending(&tx, host)?
        {
            return Err(DatabaseError::OwnerAdoptionPending);
        }
        let (mut catalog, before) = catalog_on(&tx)?;
        match key {
            PACKS_KEY => {
                catalog.packs = serde_json::from_str(value)?;
                if catalog.active_id != "default"
                    && !catalog
                        .packs
                        .iter()
                        .any(|pack| pack.id == catalog.active_id)
                {
                    catalog.active_id = "default".into();
                }
            }
            ACTIVE_KEY => catalog.active_id = value.into(),
            TEMPLATES_KEY => catalog.templates = serde_json::from_str(value)?,
            _ => return Err(invalid()),
        }
        write_catalog_on(&tx, &catalog, before)?;
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
