//! Tests for cloud sync of the automation library.

use super::merge::*;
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
    let base =
        json!({"id": "p1", "name": "Shows", "description": "", "eventIds": ["a"], "actionIds": []});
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
    let base =
        json!({"id": "p1", "name": "Shows", "description": "", "eventIds": [], "actionIds": []});
    let local =
        json!({"id": "p1", "name": "UI name", "description": "", "eventIds": [], "actionIds": []});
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
