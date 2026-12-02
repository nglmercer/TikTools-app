//! Transactional per-profile projection of owner-library record changes.
//! The owner-library command ledger remains authoritative for ordering and
//! replay; these rows retain the scoped before/after evidence needed by
//! history, review, and restore without affecting replay idempotence.
use super::{versions, Transaction, Value};
use crate::collaboration::Versioned as CollabVersioned;
use crate::control::{AutomationKind, OwnerLibraryCatalog, OwnerLibraryMutation};
use crate::db::sqlite::automation_library::profile_generation_on;
use crate::db::sqlite::DatabaseError;
use rusqlite::params;
use serde_json::Value as JsonValue;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

const PAYLOAD_FULL_LIMIT: usize = 64 * 1024;
type RecordKey = (String, String);

pub(super) struct HistoryCommandContext<'a> {
    pub(super) host_id: &'a str,
    pub(super) command_id: &'a str,
    pub(super) library_revision: i64,
    pub(super) mutation: &'a OwnerLibraryMutation,
    pub(super) actor_principal: &'a str,
    pub(super) actor_session: &'a str,
}

pub(super) struct HistorySnapshots<'a> {
    pub(super) before_catalog: &'a OwnerLibraryCatalog,
    pub(super) after_catalog: &'a OwnerLibraryCatalog,
    pub(super) before_snapshot: &'a CollabVersioned<Value>,
    pub(super) after_snapshot: &'a CollabVersioned<Value>,
}

struct HistoryInsertContext<'a> {
    host_id: &'a str,
    command_id: &'a str,
    library_revision: i64,
    parent_operation: &'a str,
    actor_principal: &'a str,
    actor_session: &'a str,
}

struct HistoryRow<'a> {
    operation: &'a str,
    profile_id: &'a str,
    kind: &'a str,
    id: &'a str,
    before: Option<&'a JsonValue>,
    after: Option<&'a JsonValue>,
    before_owner: Option<&'a str>,
    after_owner: Option<&'a str>,
}

fn invalid() -> DatabaseError {
    DatabaseError::Invalid("invalid automation profile history projection".into())
}

fn records(snapshot: &CollabVersioned<Value>) -> BTreeMap<RecordKey, JsonValue> {
    let mut result = BTreeMap::new();
    for (kind, key) in [("action", "actions"), ("event", "events")] {
        if let Some(rows) = snapshot.value.get(key).and_then(Value::as_array) {
            for row in rows {
                if let Some(id) = row.get("id").and_then(Value::as_str) {
                    result.insert((kind.to_owned(), id.to_owned()), row.clone());
                }
            }
        }
    }
    result
}

fn owners(catalog: &OwnerLibraryCatalog) -> BTreeMap<RecordKey, String> {
    let mut result = BTreeMap::new();
    for pack in &catalog.packs {
        for (kind, ids) in [("action", &pack.action_ids), ("event", &pack.event_ids)] {
            for id in ids {
                result.insert((kind.to_owned(), id.clone()), pack.id.clone());
            }
        }
    }
    result
}

fn payload(
    value: Option<&JsonValue>,
) -> Result<(&'static str, Option<String>, Option<String>), DatabaseError> {
    let Some(value) = value else {
        return Ok(("none", None, None));
    };
    let raw = serde_json::to_string(value)?;
    let digest = Sha256::digest(raw.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    if raw.len() > PAYLOAD_FULL_LIMIT {
        Ok(("digest", None, Some(digest)))
    } else {
        Ok(("full", Some(raw), Some(digest)))
    }
}

fn automation_kind(kind: &str) -> Result<AutomationKind, DatabaseError> {
    match kind {
        "action" => Ok(AutomationKind::Action),
        "event" => Ok(AutomationKind::Event),
        _ => Err(invalid()),
    }
}

fn insert_row(
    tx: &Transaction<'_>,
    context: &HistoryInsertContext<'_>,
    row: HistoryRow<'_>,
) -> Result<(), DatabaseError> {
    let generation = profile_generation_on(tx, row.profile_id)?;
    let revision = versions::current(tx, automation_kind(row.kind)?.table(), row.id)?;
    if revision <= 0 {
        return Err(invalid());
    }
    let (before_state, before_json, before_digest) = payload(row.before)?;
    let (after_state, after_json, after_digest) = payload(row.after)?;
    tx.execute(
        "INSERT INTO automation_profile_history(
            host_id,command_id,library_revision,group_id,parent_operation,operation,
            profile_id,profile_generation,record_kind,record_id,record_revision,
            before_owner_profile_id,after_owner_profile_id,
            before_payload_state,before_json,before_digest,
            after_payload_state,after_json,after_digest,
            actor_principal_id,actor_session_id,created_at
        ) VALUES (?1,?2,?3,?2,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21)",
        params![
            context.host_id,
            context.command_id,
            context.library_revision,
            context.parent_operation,
            row.operation,
            row.profile_id,
            generation,
            row.kind,
            row.id,
            revision,
            row.before_owner,
            row.after_owner,
            before_state,
            before_json,
            before_digest,
            after_state,
            after_json,
            after_digest,
            context.actor_principal,
            context.actor_session,
            super::now(),
        ],
    )?;
    Ok(())
}

/// Project every record-level content or ownership difference caused by one
/// library mutation. A transfer is represented in both profile scopes with one
/// shared command/group id; content changes stay in exactly one owning scope.
pub(super) fn project_history(
    tx: &Transaction<'_>,
    command: HistoryCommandContext<'_>,
    snapshots: HistorySnapshots<'_>,
) -> Result<(), DatabaseError> {
    let parent_operation = serde_json::to_value(command.mutation.operation())?
        .as_str()
        .ok_or_else(invalid)?
        .to_owned();
    let insert_context = HistoryInsertContext {
        host_id: command.host_id,
        command_id: command.command_id,
        library_revision: command.library_revision,
        parent_operation: &parent_operation,
        actor_principal: command.actor_principal,
        actor_session: command.actor_session,
    };
    let before_records = records(snapshots.before_snapshot);
    let after_records = records(snapshots.after_snapshot);
    let before_owners = owners(snapshots.before_catalog);
    let after_owners = owners(snapshots.after_catalog);
    let keys: BTreeSet<_> = before_records
        .keys()
        .chain(after_records.keys())
        .cloned()
        .collect();
    for key in keys {
        let before = before_records.get(&key);
        let after = after_records.get(&key);
        let before_owner = before_owners
            .get(&key)
            .cloned()
            .unwrap_or_else(|| "default".into());
        let after_owner = after_owners
            .get(&key)
            .cloned()
            .unwrap_or_else(|| "default".into());
        if before == after && before_owner == after_owner {
            continue;
        }
        let operation = if before.is_none() {
            "record-create"
        } else if after.is_none() {
            "record-delete"
        } else if before_owner != after_owner {
            "record-transfer"
        } else {
            "record-update"
        };
        let mut scopes = BTreeSet::new();
        if operation == "record-transfer" {
            scopes.insert(before_owner.clone());
            scopes.insert(after_owner.clone());
        } else if after.is_some() {
            scopes.insert(after_owner.clone());
        } else {
            scopes.insert(before_owner.clone());
        }
        for profile in scopes {
            insert_row(
                tx,
                &insert_context,
                HistoryRow {
                    operation,
                    profile_id: &profile,
                    kind: &key.0,
                    id: &key.1,
                    before,
                    after,
                    before_owner: before.is_some().then_some(before_owner.as_str()),
                    after_owner: after.is_some().then_some(after_owner.as_str()),
                },
            )?;
        }
    }
    Ok(())
}
