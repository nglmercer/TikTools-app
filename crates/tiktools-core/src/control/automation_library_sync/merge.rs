//! Three-way merge of the local library, the Cloud snapshot and the sync base.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

use super::*;

#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct LibraryMerge {
    /// The merged state of every record that survives. Removed records are absent.
    pub(super) merged: BTreeMap<String, Value>,
    /// Records whose local state must change: `Some` to create or update, `None` to remove.
    pub(super) local_changes: BTreeMap<String, Option<Value>>,
    /// Whether the merged library differs from the Cloud record and must be published.
    pub(super) publish: bool,
    /// Records changed on both sides with different content.
    pub(super) conflicts: usize,
}

/// Merges one profile changed on both sides. Name and description are scalars: a side
/// that did not change them takes the other side's value, and two different changes
/// are a conflict (the UI wins on the UI). Membership lists are merged as sets against
/// the base, so each side's additions survive and each side's removals apply. Returns
/// the merged profile and the number of scalar conflicts.
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
pub(super) fn merge_profile(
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
pub(super) fn merge_id_sets(base: &[String], local: &[String], remote: &[String]) -> Vec<String> {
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
pub(super) fn merge_library(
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
#[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
pub(super) fn published_snapshot(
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
