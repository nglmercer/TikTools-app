use super::*;
use crate::{
    collaboration::CommandRequest,
    control::{
        owner_library_definition_digest, owner_library_digest, owner_library_versions_digest,
        AutomationKind, OwnerLibraryEntry, OwnerLibraryHistoryQuery, OwnerLibraryMutation,
        OwnerLibraryProfile, OwnerLibraryProfileReview, OwnerLibraryReceipt, OwnerLibrarySubmit,
    },
    db::{BehaviorSave, CommandTransaction},
};
use std::path::PathBuf;

struct Fixture {
    db: DatabaseManager,
    root: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "tt-library-db-{}-{}",
            std::process::id(),
            fastrand::u64(..)
        ));
        let paths = crate::db::test_templates::materialize(&root);
        Self {
            db: DatabaseManager::new(paths),
            root,
        }
    }
    fn connection(&self) -> Connection {
        self.db.open(&self.db.automation_path()).unwrap()
    }
    fn legacy(&self, key: &str, value: &str) {
        self.db.open(&self.db.points_path()).unwrap().execute(
            "INSERT INTO app_state(key,value,updated_at) VALUES (?1,?2,1) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key,value],
        ).unwrap();
    }
    fn snapshot(
        &self,
    ) -> (
        OwnerLibraryCatalog,
        String,
        Versioned<Value>,
        BTreeMap<String, u32>,
    ) {
        self.db.automation_library_snapshot().unwrap()
    }
    fn input(&self, mutation: OwnerLibraryMutation) -> OwnerLibrarySubmit {
        let (_, revision, definitions, _) = self.snapshot();
        OwnerLibrarySubmit {
            mutation,
            expected_revision: revision,
            definition_digest: owner_library_definition_digest(
                &definitions.value,
                &definitions.resource_versions,
            ),
            host_id: "host".into(),
            host_instance_id: "instance".into(),
            provenance: None,
        }
    }
    fn execute(
        &self,
        input: &OwnerLibrarySubmit,
        serial: u128,
    ) -> Result<(Versioned<Value>, bool), DatabaseError> {
        self.db.execute_automation_library_command(
            input,
            &CommandTransaction {
                principal_id: "local-owner".into(),
                session_id: "local-owner".into(),
                authorization: None,
                request: CommandRequest {
                    command_id: format!("owner-library-{serial:032x}"),
                    host_instance_id: input.host_instance_id.clone(),
                    expected_revision: input.expected_revision.clone(),
                },
                current_instance_id: "instance".into(),
                max_ids_per_principal: 10_000,
            },
        )
    }
    fn apply(&self, mutation: OwnerLibraryMutation, serial: u128) -> Versioned<Value> {
        let input = self.input(mutation);
        let (result, fresh) = self.execute(&input, serial).unwrap();
        assert!(fresh);
        let receipt: OwnerLibraryReceipt = serde_json::from_value(result.value.clone()).unwrap();
        let (catalog, revision, definitions, _) = self.snapshot();
        assert_eq!(receipt.revision, revision);
        assert_eq!(
            receipt.catalog_digest,
            owner_library_digest(&json!(catalog))
        );
        assert_eq!(
            receipt.definition_digest,
            owner_library_definition_digest(&definitions.value, &definitions.resource_versions)
        );
        assert_eq!(
            receipt.versions_digest,
            owner_library_versions_digest(&result.resource_versions)
        );
        assert_eq!(
            receipt.affected_resources as usize,
            result.resource_versions.len()
        );
        assert_eq!(result.resource_versions[0].scope, "library");
        assert_eq!(result.resource_versions[0].id, "catalog");
        assert!(result
            .resource_versions
            .iter()
            .skip(1)
            .map(|v| (&v.scope, &v.id))
            .is_sorted());
        result
    }
    fn save(&self, kind: AutomationKind, id: &str) {
        self.db
            .save_behavior_versioned(kind.table(), &record(id), Some("0"), BehaviorSave::Create)
            .unwrap();
    }
    fn body(&self, kind: AutomationKind, id: &str) -> Versioned<Option<Value>> {
        self.db.behavior_get_versioned(kind.table(), id).unwrap()
    }
    fn counts(&self) -> (i64, i64, i64, i64, i64, i64) {
        self.connection().query_row("SELECT (SELECT count(*) FROM behavior_actions),(SELECT count(*) FROM behavior_events),(SELECT count(*) FROM behavior_provenance),(SELECT count(*) FROM control_resource_versions),(SELECT count(*) FROM control_resource_outbox),(SELECT count(*) FROM control_commands)", [], |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
fn record(id: &str) -> Value {
    json!({"id":id,"name":format!("Record {id}"),"enabled":false,"typeId":"core.log","config":{"message":"private-source"}})
}
fn entry(action: &str, event: &str) -> OwnerLibraryEntry {
    OwnerLibraryEntry {
        actions: vec![record(action)],
        event: json!({"id":event,"name":format!("Event {event}"),"enabled":false,"trigger":"test","actionIds":[action]}),
    }
}
fn template(id: &str) -> Value {
    json!({"templateVersion":1,"id":id,"title":"Template","actions":[{"name":"Log","typeId":"core.log","config":{"message":"private-template-source"}}],"event":{"name":"Gift","trigger":"tiktok.gift"}})
}
fn profile(id: &str) -> OwnerLibraryMutation {
    OwnerLibraryMutation::CreateProfile {
        id: id.into(),
        name: format!("Profile {id}"),
        description: "Description".into(),
    }
}
fn apply(entry: OwnerLibraryEntry, profile_id: &str) -> OwnerLibraryMutation {
    OwnerLibraryMutation::ApplyTemplate {
        entry,
        profile_id: profile_id.into(),
        additional_entries: None,
        templates: None,
    }
}

#[test]
fn migration_is_copy_once_revision_zero_and_preserves_unicode_and_points_source() {
    let f = Fixture::new();
    assert!(!f.db.automation_library_exists().unwrap());
    assert!(!f.db.automation_library_legacy_exists().unwrap());
    let packs =
        json!([{"id":"ñ","name":"Perfil ñ","description":"","actionIds":["absent"],"eventIds":[]}])
            .to_string();
    f.legacy(PACKS_KEY, &packs);
    assert!(f.db.automation_library_legacy_exists().unwrap());
    f.legacy(ACTIVE_KEY, "ñ");
    f.legacy(
        TEMPLATES_KEY,
        &json!({"templates":[template("legacy-template")]}).to_string(),
    );
    f.legacy("unrelated.secret", "DO-NOT-EXPORT");
    let (catalog, revision, definitions, _) = f.snapshot();
    assert_eq!(revision, "0");
    assert_eq!(catalog.active_id, "ñ");
    assert_eq!(catalog.packs[0].id, "ñ");
    assert_eq!(catalog.templates.len(), 1);
    assert!(definitions.resource_versions.is_empty());
    assert_eq!(f.counts(), (0, 0, 0, 0, 0, 0));
    f.legacy(PACKS_KEY, "CORRUPTED-AFTER-COPY");
    assert_eq!(f.snapshot().0, catalog);
    let values = f.db.automation_library_legacy_state().unwrap();
    assert_eq!(values.len(), 3);
    assert!(!format!("{values:?}").contains("DO-NOT-EXPORT"));
    assert_eq!(values[ACTIVE_KEY], "ñ");
    assert_eq!(
        f.db.automation_library_legacy_get("unrelated.secret")
            .unwrap(),
        None
    );
    let source: String =
        f.db.open(&f.db.points_path())
            .unwrap()
            .query_row(
                "SELECT value FROM app_state WHERE key=?1",
                [PACKS_KEY],
                |r| r.get(0),
            )
            .unwrap();
    assert_eq!(source, "CORRUPTED-AFTER-COPY");
}

#[test]
fn pre_generation_catalogs_are_repaired_without_rewriting_the_catalog() {
    let f = Fixture::new();
    f.apply(profile("legacy"), 1);
    assert_eq!(f.snapshot().1, "1");
    f.connection()
        .execute_batch(
            "DELETE FROM automation_library_generation_migration;
             DELETE FROM automation_profile_generations WHERE profile_id='legacy';
             INSERT INTO automation_profile_generations(profile_id,generation,deleted,created_at,updated_at)
             VALUES ('stale',1,0,1,1),('default',4,0,1,1);",
        )
        .unwrap();

    let (_, revision, _, generations) = f.snapshot();
    assert_eq!(revision, "1");
    assert_eq!(generations.get("default"), Some(&1));
    assert_eq!(generations.get("legacy"), Some(&1));
    assert!(!generations.contains_key("stale"));
    assert_eq!(generations.len(), 2);

    let rows: Vec<(String, i64, i64)> = f
        .connection()
        .prepare(
            "SELECT profile_id,generation,deleted FROM automation_profile_generations ORDER BY profile_id",
        )
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        rows,
        vec![
            ("default".into(), 4, 1),
            ("legacy".into(), 1, 0),
            ("stale".into(), 1, 1),
        ]
    );
    assert_eq!(f.snapshot().1, "1");
    let markers: i64 = f
        .connection()
        .query_row(
            "SELECT count(*) FROM automation_library_generation_migration",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(markers, 1);
}

#[test]
fn legacy_membership_ambiguity_migrates_conservatively_to_default() {
    let f = Fixture::new();
    f.legacy(
        PACKS_KEY,
        &json!([
            {"id":"a","name":"A","description":"","eventIds":[],"actionIds":["shared"]},
            {"id":"b","name":"B","description":"","eventIds":[],"actionIds":["shared"]}
        ])
        .to_string(),
    );
    let (catalog, revision, _, _) = f.snapshot();
    assert_eq!(revision, "0");
    assert!(catalog.packs.iter().all(|pack| pack.action_ids.is_empty()));
    assert_eq!(catalog.packs.len(), 2);
}

#[test]
fn save_record_assigns_exactly_one_owner_and_assign_record_transfers() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    f.apply(profile("b"), 2);
    let saved = f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: record("owned"),
            profile_id: "a".into(),
        },
        3,
    );
    assert!(saved
        .resource_versions
        .iter()
        .any(|version| version.scope == "action"
            && version.id == "owned"
            && version.revision == "1"));
    let catalog = f.snapshot().0;
    assert_eq!(catalog.packs[0].action_ids, ["owned"]);
    assert!(catalog.packs[1].action_ids.is_empty());

    let mut changed = record("owned");
    changed["name"] = "Owned changed".into();
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: changed,
            profile_id: "b".into(),
        },
        4,
    );
    let catalog = f.snapshot().0;
    assert!(catalog.packs[0].action_ids.is_empty());
    assert_eq!(catalog.packs[1].action_ids, ["owned"]);
    let body = f.body(AutomationKind::Action, "owned");
    assert_eq!(body.value.unwrap()["name"], "Owned changed");
    assert_eq!(body.resource_versions[0].revision, "2");

    f.apply(
        OwnerLibraryMutation::AssignRecord {
            kind: AutomationKind::Action,
            id: "owned".into(),
            profile_id: "default".into(),
        },
        5,
    );
    let catalog = f.snapshot().0;
    assert!(catalog.packs.iter().all(|pack| pack.action_ids.is_empty()));
    assert!(f.body(AutomationKind::Action, "owned").value.is_some());
}

#[test]
fn corrupt_legacy_values_and_duplicate_profiles_never_partially_initialize() {
    for (key,value) in [
        (PACKS_KEY,"{".to_owned()),
        (PACKS_KEY,json!([{"id":"a","name":"A","description":"","eventIds":[],"actionIds":[]},{"id":"a","name":"B","description":"","eventIds":[],"actionIds":[]}]).to_string()),
        (TEMPLATES_KEY,json!([template("valid-template"),{"templateVersion":9,"id":"invalid"}]).to_string()),
        (TEMPLATES_KEY,json!([template("same-template"),template("same-template")]).to_string()),
        (ACTIVE_KEY,"missing-profile".to_owned()),
    ] {
        let f=Fixture::new(); f.legacy(key,&value);
        assert!(f.db.ensure_automation_library().is_err());
        assert!(!f.db.automation_library_exists().unwrap());
        let counts:(i64,i64)=f.connection().query_row("SELECT (SELECT count(*) FROM automation_library_catalog),(SELECT count(*) FROM automation_library_migration)",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
        assert_eq!(counts,(0,0));
        let stored:String=f.db.open(&f.db.points_path()).unwrap().query_row("SELECT value FROM app_state WHERE key=?1",[key],|r|r.get(0)).unwrap();
        assert_eq!(stored,value);
    }
}

#[test]
fn closed_operations_and_noops_advance_catalog_once_with_exact_receipts() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    let created = f.apply(apply(entry("same", "same"), "a"), 2);
    assert_eq!(
        created
            .resource_versions
            .iter()
            .map(|v| v.scope.as_str())
            .collect::<Vec<_>>(),
        ["library", "action", "event"]
    );
    f.apply(profile("b"), 3);
    f.apply(
        OwnerLibraryMutation::AssignRecord {
            kind: AutomationKind::Action,
            id: "same".into(),
            profile_id: "b".into(),
        },
        4,
    );
    assert!(f.snapshot().0.packs[0].action_ids.is_empty());
    assert_eq!(f.snapshot().0.packs[1].action_ids, ["same"]); // Assignment is an ownership transfer.
    let switched = f.apply(OwnerLibraryMutation::SwitchProfile { id: "a".into() }, 5);
    assert_eq!(switched.resource_versions.len(), 3);
    assert_eq!(
        f.body(AutomationKind::Action, "same").value.unwrap()["enabled"],
        false
    );
    assert_eq!(
        f.body(AutomationKind::Event, "same").resource_versions[0].revision,
        "2"
    );
    f.apply(OwnerLibraryMutation::SwitchProfile { id: "a".into() }, 6);
    assert_eq!(
        f.body(AutomationKind::Action, "same").resource_versions[0].revision,
        "3"
    );
    f.apply(
        OwnerLibraryMutation::ImportTemplates {
            templates: vec![template("custom-one")],
        },
        7,
    );
    let mut replacement = template("custom-one");
    replacement["title"] = "Replacement".into();
    f.apply(
        OwnerLibraryMutation::ImportTemplates {
            templates: vec![replacement],
        },
        8,
    );
    assert_eq!(f.snapshot().0.templates.len(), 1);
    assert_eq!(f.snapshot().0.templates[0]["title"], "Replacement");
    f.apply(
        OwnerLibraryMutation::DeleteTemplate {
            id: "custom-one".into(),
        },
        9,
    );
    f.apply(
        OwnerLibraryMutation::DeleteTemplate {
            id: "custom-one".into(),
        },
        10,
    );
    f.apply(
        OwnerLibraryMutation::ImportProfile {
            profile: OwnerLibraryProfile {
                id: "b".into(),
                name: "Imported".into(),
                description: "".into(),
            },
            entries: vec![entry("new-a", "new-e")],
            templates: None,
        },
        11,
    );
    assert_eq!(f.snapshot().0.active_id, "b");
    f.apply(OwnerLibraryMutation::DeleteProfile { id: "b".into() }, 12);
    assert_eq!(f.snapshot().1, "12");
    assert_eq!(f.snapshot().0.active_id, "default");
    assert!(f.body(AutomationKind::Action, "new-a").value.is_none());
    assert!(f.db.load_behavior_runtime_snapshot().is_ok()); // Catalog metadata has no fictitious behavior authority.
}

#[test]
fn profile_history_projection_is_scoped_grouped_persistent_and_generation_safe() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: record("history-a"),
            profile_id: "a".into(),
        },
        2,
    );
    let mut changed = record("history-a");
    changed["name"] = json!("Changed history action");
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: changed,
            profile_id: "a".into(),
        },
        3,
    );
    f.apply(profile("b"), 4);
    f.apply(
        OwnerLibraryMutation::AssignRecord {
            kind: AutomationKind::Action,
            id: "history-a".into(),
            profile_id: "b".into(),
        },
        5,
    );
    f.apply(
        OwnerLibraryMutation::DeleteRecord {
            kind: AutomationKind::Action,
            id: "history-a".into(),
        },
        6,
    );

    type HistoryProjectionRow = (String, String, i64, i64, String, String, String, String);
    let rows: Vec<HistoryProjectionRow> = f
        .connection()
        .prepare(
            "SELECT operation,profile_id,profile_generation,record_revision,
                    before_payload_state,after_payload_state,parent_operation,group_id
             FROM automation_profile_history ORDER BY history_id",
        )
        .unwrap()
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
                row.get(7)?,
            ))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(rows.len(), 5);
    assert_eq!(
        rows.iter().map(|row| row.0.as_str()).collect::<Vec<_>>(),
        vec![
            "record-create",
            "record-update",
            "record-transfer",
            "record-transfer",
            "record-delete"
        ]
    );
    assert_eq!(rows[0].1, "a");
    assert_eq!(rows[0].2, 1);
    assert_eq!(rows[0].4, "none");
    assert_eq!(rows[0].5, "full");
    assert_eq!(rows[0].6, "save-record");
    assert_eq!(rows[2].1, "a");
    assert_eq!(rows[3].1, "b");
    assert_eq!(rows[2].7, rows[3].7);
    let owners: Vec<(Option<String>, Option<String>)> = f
        .connection()
        .prepare(
            "SELECT before_owner_profile_id,after_owner_profile_id FROM automation_profile_history
             WHERE operation='record-transfer' ORDER BY history_id",
        )
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        owners,
        vec![
            (Some("a".into()), Some("b".into())),
            (Some("a".into()), Some("b".into()))
        ]
    );
    assert_eq!(rows[4].1, "b");
    assert_eq!(rows[4].3, 3);
    let after: String = f
        .connection()
        .query_row(
            "SELECT after_json FROM automation_profile_history WHERE operation='record-create'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(after.contains("private-source"));

    f.apply(OwnerLibraryMutation::DeleteProfile { id: "b".into() }, 7);
    f.apply(profile("b"), 8);
    let (generation, deleted): (i64, i64) = f
        .connection()
        .query_row(
            "SELECT generation,deleted FROM automation_profile_generations WHERE profile_id='b'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!((generation, deleted), (2, 0));
}

#[test]
fn history_projection_failure_rolls_back_record_catalog_receipt_and_command() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    f.connection()
        .execute_batch(
            "CREATE TRIGGER fail_profile_history BEFORE INSERT ON automation_profile_history
             BEGIN SELECT RAISE(ABORT,'injected history failure'); END;",
        )
        .unwrap();
    let input = f.input(OwnerLibraryMutation::SaveRecord {
        kind: AutomationKind::Action,
        record: record("atomic-history"),
        profile_id: "a".into(),
    });
    assert!(f.execute(&input, 2).is_err());

    assert!(f
        .body(AutomationKind::Action, "atomic-history")
        .value
        .is_none());
    assert_eq!(f.snapshot().1, "1");
    let counts: (i64, i64, i64) = f
        .connection()
        .query_row(
            "SELECT (SELECT count(*) FROM automation_profile_history),
                    (SELECT count(*) FROM control_commands),
                    (SELECT count(*) FROM control_resource_outbox)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(counts, (0, 1, 1));
    f.connection()
        .execute_batch("DROP TRIGGER fail_profile_history")
        .unwrap();

    f.execute(&input, 2).unwrap();
    assert!(f
        .body(AutomationKind::Action, "atomic-history")
        .value
        .is_some());
    assert_eq!(f.snapshot().1, "2");
    assert_eq!(
        f.connection()
            .query_row(
                "SELECT count(*) FROM automation_profile_history",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        1
    );
}

#[test]
fn oversized_history_projection_payload_uses_digest_only_without_dropping_the_projection() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    let mut large = record("large-history");
    large["config"]["message"] = json!("x".repeat(70 * 1024));
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: large,
            profile_id: "a".into(),
        },
        2,
    );

    let row: (String, Option<String>, i64, i64) = f
        .connection()
        .query_row(
            "SELECT after_payload_state,after_json,length(after_digest),coalesce(length(before_digest),0) FROM automation_profile_history",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!(row.0, "digest");
    assert_eq!(row.1, None);
    assert_eq!(row.2, 64);
    assert_eq!(row.3, 0);
}

#[test]
fn scoped_history_pages_are_newest_first_host_scoped_and_generation_fenced() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    for (serial, id) in [(2, "history-one"), (3, "history-two"), (4, "history-three")] {
        f.apply(
            OwnerLibraryMutation::SaveRecord {
                kind: AutomationKind::Action,
                record: record(id),
                profile_id: "a".into(),
            },
            serial,
        );
    }
    let query = |before: Option<String>| OwnerLibraryHistoryQuery {
        host_id: "host".into(),
        profile_id: "a".into(),
        profile_generation: 1,
        before,
        limit: 2,
    };
    let first = f.db.automation_profile_history_page(&query(None)).unwrap();
    assert_eq!(first.items.len(), 2);
    assert_eq!(first.items[0].record_id, "history-three");
    assert_eq!(first.items[1].record_id, "history-two");
    assert_eq!(first.items[0].host_id, "host");
    assert_eq!(first.items[0].library_revision, "4");
    assert!(!first.truncated);
    let cursor = first.next_before.clone().unwrap();
    assert_eq!(cursor, first.items[1].history_id);

    let second =
        f.db.automation_profile_history_page(&query(Some(cursor)))
            .unwrap();
    assert_eq!(second.items.len(), 1);
    assert_eq!(second.items[0].record_id, "history-one");
    assert_eq!(second.next_before, None);

    let mut other_host = query(None);
    other_host.host_id = "other-host".into();
    assert!(f
        .db
        .automation_profile_history_page(&other_host)
        .unwrap()
        .items
        .is_empty());

    f.apply(OwnerLibraryMutation::DeleteProfile { id: "a".into() }, 5);
    f.apply(profile("a"), 6);
    let error =
        f.db.automation_profile_history_page(&query(None))
            .unwrap_err();
    assert!(
        matches!(error, DatabaseError::Invalid(message) if message == "stale automation profile generation")
    );
    let mut recreated = query(None);
    recreated.profile_generation = 2;
    assert!(f
        .db
        .automation_profile_history_page(&recreated)
        .unwrap()
        .items
        .is_empty());
}

#[test]
fn profile_review_watermark_tracks_exact_scope_and_survives_only_its_generation() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    for (serial, id) in [(2, "review-one"), (3, "review-two")] {
        f.apply(
            OwnerLibraryMutation::SaveRecord {
                kind: AutomationKind::Action,
                record: record(id),
                profile_id: "a".into(),
            },
            serial,
        );
    }
    let scope = || OwnerLibraryProfileReview {
        host_id: "host".into(),
        profile_id: "a".into(),
        profile_generation: 1,
    };
    let query = OwnerLibraryHistoryQuery {
        host_id: "host".into(),
        profile_id: "a".into(),
        profile_generation: 1,
        before: None,
        limit: 10,
    };
    assert_eq!(
        f.db.automation_profile_history_page(&query)
            .unwrap()
            .reviewed_history_id,
        "0"
    );
    let newest: String = f
        .connection()
        .query_row(
            "SELECT max(history_id) FROM automation_profile_history",
            [],
            |row| row.get::<_, i64>(0),
        )
        .unwrap()
        .to_string();
    let reviewed = f.db.automation_profile_mark_reviewed(&scope()).unwrap();
    assert_eq!(reviewed.reviewed_history_id, newest);

    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: record("review-three"),
            profile_id: "a".into(),
        },
        4,
    );
    assert_eq!(
        f.db.automation_profile_history_page(&query)
            .unwrap()
            .reviewed_history_id,
        newest
    );

    let mut foreign = scope();
    foreign.host_id = "other-host".into();
    assert_eq!(
        f.db.automation_profile_mark_reviewed(&foreign)
            .unwrap()
            .reviewed_history_id,
        "0"
    );

    f.apply(OwnerLibraryMutation::DeleteProfile { id: "a".into() }, 5);
    f.apply(profile("a"), 6);
    let generations = &f.snapshot().3;
    assert_eq!(generations.get("default"), Some(&1));
    assert_eq!(generations.get("a"), Some(&2));
    let stale = f.db.automation_profile_mark_reviewed(&scope()).unwrap_err();
    assert!(
        matches!(stale, DatabaseError::Invalid(message) if message == "stale automation profile generation")
    );
    let mut missing = scope();
    missing.profile_id = "missing".into();
    assert!(matches!(
        f.db.automation_profile_mark_reviewed(&missing),
        Err(DatabaseError::NotFound)
    ));
}

#[test]
fn reset_profile_inverts_unreviewed_content_creation_deletion_and_transfer_scopes() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    f.apply(profile("b"), 2);
    let baseline = record("reset-original");
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: baseline.clone(),
            profile_id: "a".into(),
        },
        3,
    );
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: record("reset-deleted"),
            profile_id: "a".into(),
        },
        4,
    );
    let scope = || OwnerLibraryProfileReview {
        host_id: "host".into(),
        profile_id: "a".into(),
        profile_generation: 1,
    };
    f.db.automation_profile_mark_reviewed(&scope()).unwrap();

    let mut modified = baseline.clone();
    modified["config"]["message"] = json!("modified-after-review");
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: modified,
            profile_id: "a".into(),
        },
        5,
    );
    f.apply(
        OwnerLibraryMutation::AssignRecord {
            kind: AutomationKind::Action,
            id: "reset-original".into(),
            profile_id: "b".into(),
        },
        6,
    );
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: record("reset-created"),
            profile_id: "a".into(),
        },
        7,
    );
    f.apply(
        OwnerLibraryMutation::DeleteRecord {
            kind: AutomationKind::Action,
            id: "reset-deleted".into(),
        },
        8,
    );

    f.apply(
        OwnerLibraryMutation::ResetProfile {
            profile_id: "a".into(),
            profile_generation: 1,
            kind: None,
            record_id: None,
        },
        9,
    );

    assert_eq!(
        f.body(AutomationKind::Action, "reset-original").value,
        Some(baseline.clone())
    );
    assert_eq!(
        f.body(AutomationKind::Action, "reset-deleted").value,
        Some(record("reset-deleted"))
    );
    assert!(f
        .body(AutomationKind::Action, "reset-created")
        .value
        .is_none());
    let (catalog, _, _, _) = f.snapshot();
    let pack = |id: &str| catalog.packs.iter().find(|pack| pack.id == id).unwrap();
    assert!(pack("a").action_ids.contains(&"reset-original".to_owned()));
    assert!(pack("a").action_ids.contains(&"reset-deleted".to_owned()));
    assert!(!pack("b").action_ids.contains(&"reset-original".to_owned()));
    assert!(!pack("a").action_ids.contains(&"reset-created".to_owned()));

    // The inverse rows themselves make the remaining net transition empty, so
    // repeating reset does not oscillate or resurrect any record.
    f.apply(
        OwnerLibraryMutation::ResetProfile {
            profile_id: "a".into(),
            profile_generation: 1,
            kind: None,
            record_id: None,
        },
        10,
    );
    assert_eq!(
        f.body(AutomationKind::Action, "reset-original").value,
        Some(baseline)
    );
}

#[test]
fn reset_profile_refuses_when_the_record_changed_after_leaving_the_scope() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    f.apply(profile("b"), 2);
    let baseline = record("reset-out-of-scope");
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: baseline.clone(),
            profile_id: "a".into(),
        },
        3,
    );
    let scope = OwnerLibraryProfileReview {
        host_id: "host".into(),
        profile_id: "a".into(),
        profile_generation: 1,
    };
    f.db.automation_profile_mark_reviewed(&scope).unwrap();
    f.apply(
        OwnerLibraryMutation::AssignRecord {
            kind: AutomationKind::Action,
            id: "reset-out-of-scope".into(),
            profile_id: "b".into(),
        },
        4,
    );
    let mut destination_edit = baseline.clone();
    destination_edit["config"]["message"] = json!("edited-in-destination");
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: destination_edit.clone(),
            profile_id: "b".into(),
        },
        5,
    );

    let input = f.input(OwnerLibraryMutation::ResetProfile {
        profile_id: "a".into(),
        profile_generation: 1,
        kind: Some(AutomationKind::Action),
        record_id: Some("reset-out-of-scope".into()),
    });
    let error = f.execute(&input, 6).unwrap_err();
    assert!(
        matches!(error, DatabaseError::Invalid(message) if message == "automation profile reset record changed after its scoped history")
    );
    assert_eq!(
        f.body(AutomationKind::Action, "reset-out-of-scope").value,
        Some(destination_edit)
    );
    let (catalog, _, _, _) = f.snapshot();
    let pack = |id: &str| catalog.packs.iter().find(|pack| pack.id == id).unwrap();
    assert!(!pack("a")
        .action_ids
        .contains(&"reset-out-of-scope".to_owned()));
    assert!(pack("b")
        .action_ids
        .contains(&"reset-out-of-scope".to_owned()));
}

#[test]
fn reset_profile_kind_filter_preserves_the_other_record_kind() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: record("kind-action"),
            profile_id: "a".into(),
        },
        2,
    );
    let event = json!({"id":"kind-event","name":"Kind event","enabled":false,"trigger":"test","actionIds":[]});
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Event,
            record: event.clone(),
            profile_id: "a".into(),
        },
        3,
    );
    let scope = OwnerLibraryProfileReview {
        host_id: "host".into(),
        profile_id: "a".into(),
        profile_generation: 1,
    };
    f.db.automation_profile_mark_reviewed(&scope).unwrap();
    f.apply(
        OwnerLibraryMutation::DeleteRecord {
            kind: AutomationKind::Action,
            id: "kind-action".into(),
        },
        4,
    );
    f.apply(
        OwnerLibraryMutation::DeleteRecord {
            kind: AutomationKind::Event,
            id: "kind-event".into(),
        },
        5,
    );

    f.apply(
        OwnerLibraryMutation::ResetProfile {
            profile_id: "a".into(),
            profile_generation: 1,
            kind: Some(AutomationKind::Action),
            record_id: None,
        },
        6,
    );

    assert_eq!(
        f.body(AutomationKind::Action, "kind-action").value,
        Some(record("kind-action"))
    );
    assert!(f.body(AutomationKind::Event, "kind-event").value.is_none());
    let input = f.input(OwnerLibraryMutation::ResetProfile {
        profile_id: "a".into(),
        profile_generation: 1,
        kind: None,
        record_id: Some("kind-action".into()),
    });
    let error = crate::control::owner_library::validate_owner_library_submit(&input).unwrap_err();
    assert_eq!(error.code, "invalid_params");
}

#[test]
fn reset_profile_refuses_to_cascade_into_events_outside_its_scope() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    f.apply(profile("b"), 2);
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: record("reset-shared-action"),
            profile_id: "a".into(),
        },
        3,
    );
    let event = json!({
        "id":"reset-foreign-event",
        "name":"Foreign event",
        "enabled":false,
        "trigger":"test",
        "actionIds":["reset-shared-action"]
    });
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Event,
            record: event.clone(),
            profile_id: "b".into(),
        },
        4,
    );

    let input = f.input(OwnerLibraryMutation::ResetProfile {
        profile_id: "a".into(),
        profile_generation: 1,
        kind: None,
        record_id: None,
    });
    let error = f.execute(&input, 5).unwrap_err();
    assert!(
        matches!(error, DatabaseError::Invalid(message) if message == "automation profile reset action is still referenced outside its scope")
    );
    assert_eq!(
        f.body(AutomationKind::Action, "reset-shared-action").value,
        Some(record("reset-shared-action"))
    );
    assert_eq!(
        f.body(AutomationKind::Event, "reset-foreign-event").value,
        Some(event)
    );
    let reset_rows: i64 = f
        .connection()
        .query_row(
            "SELECT count(*) FROM automation_profile_history WHERE parent_operation='reset-profile'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(reset_rows, 0);
}

#[test]
fn reset_profile_rejects_digest_only_baselines_atomically() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    let mut large = record("reset-large");
    large["config"]["message"] = json!("x".repeat(70 * 1024));
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: large.clone(),
            profile_id: "a".into(),
        },
        2,
    );
    let scope = OwnerLibraryProfileReview {
        host_id: "host".into(),
        profile_id: "a".into(),
        profile_generation: 1,
    };
    f.db.automation_profile_mark_reviewed(&scope).unwrap();
    let mut modified = large;
    modified["config"]["suffix"] = json!("small-change");
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: modified.clone(),
            profile_id: "a".into(),
        },
        3,
    );
    let commands_before: i64 = f
        .connection()
        .query_row("SELECT count(*) FROM control_commands", [], |row| {
            row.get(0)
        })
        .unwrap();

    let input = f.input(OwnerLibraryMutation::ResetProfile {
        profile_id: "a".into(),
        profile_generation: 1,
        kind: None,
        record_id: None,
    });
    let error = f.execute(&input, 4).unwrap_err();
    assert!(
        matches!(error, DatabaseError::Invalid(message) if message == "automation profile reset baseline payload is unavailable")
    );
    assert_eq!(
        f.body(AutomationKind::Action, "reset-large").value,
        Some(modified)
    );
    let commands_after: i64 = f
        .connection()
        .query_row("SELECT count(*) FROM control_commands", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(commands_after, commands_before);
}

#[test]
fn delete_record_removes_ownership_and_cascades_references_in_one_library_transition() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: record("owned"),
            profile_id: "a".into(),
        },
        2,
    );
    f.db.save_behavior_versioned(
        "behavior_actions",
        &record("keep"),
        Some("0"),
        BehaviorSave::Create,
    )
    .unwrap();
    f.db.save_behavior_versioned(
        "behavior_events",
        &json!({"id":"survivor","name":"Survivor","enabled":false,"trigger":"test","actionIds":["owned","keep"]}),
        Some("0"),
        BehaviorSave::Create,
    )
    .unwrap();

    let result = f.apply(
        OwnerLibraryMutation::DeleteRecord {
            kind: AutomationKind::Action,
            id: "owned".into(),
        },
        3,
    );

    assert_eq!(result.resource_versions.len(), 3); // catalog, deleted action, cascaded event.
    assert!(f.body(AutomationKind::Action, "owned").value.is_none());
    assert!(f.snapshot().0.packs[0].action_ids.is_empty());
    assert_eq!(
        f.body(AutomationKind::Event, "survivor").value.unwrap()["actionIds"],
        json!(["keep"])
    );

    f.apply(
        OwnerLibraryMutation::SaveRecord {
            kind: AutomationKind::Action,
            record: record("owned"),
            profile_id: "default".into(),
        },
        4,
    );
    assert!(f.snapshot().0.packs[0].action_ids.is_empty());
    assert!(f.body(AutomationKind::Action, "owned").value.is_some());
}

#[test]
fn catalog_cas_and_universe_digest_detect_new_deleted_and_changed_definitions() {
    let f = Fixture::new();
    let stale = f.input(profile("stale"));
    f.apply(profile("first"), 1);
    assert!(
        matches!(f.execute(&stale,2),Err(DatabaseError::RevisionConflict(v)) if v.scope=="library" && v.revision=="1")
    );
    for change in 0..3 {
        let reviewed = f.input(profile(&format!("conflict-{change}")));
        if change == 0 {
            f.save(AutomationKind::Action, "external");
        } else if change == 1 {
            f.db.set_behavior_enabled_versioned("behavior_actions", "external", true, Some("1"))
                .unwrap();
        } else {
            f.db.delete_behavior_versioned("behavior_actions", "external", Some("2"))
                .unwrap();
        }
        assert!(matches!(
            f.execute(&reviewed, 10 + change),
            Err(DatabaseError::LibraryDefinitionConflict)
        ));
        assert_eq!(f.snapshot().1, "1");
    }
}

#[test]
fn graph_existing_and_tombstone_collisions_roll_back_every_store() {
    let f = Fixture::new();
    f.save(AutomationKind::Event, "collision");
    for tombstone in [false, true] {
        if tombstone {
            f.db.delete_behavior_versioned("behavior_events", "collision", Some("1"))
                .unwrap();
        }
        let input = f.input(apply(entry("first-new-action", "collision"), "default"));
        let before = f.counts();
        assert!(matches!(
            f.execute(&input, 1 + u128::from(tombstone)),
            Err(DatabaseError::RevisionConflict(_))
        ));
        assert_eq!(f.counts(), before);
        assert!(f
            .body(AutomationKind::Action, "first-new-action")
            .value
            .is_none());
        assert_eq!(f.snapshot().1, "0");
    }
}

#[test]
fn compound_graph_gallery_import_is_atomic_and_replacing_profile_leaves_old_graph_default() {
    let f = Fixture::new();
    f.apply(profile("p"), 1);
    f.apply(apply(entry("old-a", "old-e"), "p"), 2);
    let input = f.input(OwnerLibraryMutation::ApplyTemplate {
        entry: entry("new-a", "new-e"),
        profile_id: "p".into(),
        additional_entries: Some(vec![entry("extra-a", "extra-e")]),
        templates: Some(vec![template("same-template"), template("same-template")]),
    });
    let before = f.counts();
    assert!(f.execute(&input, 3).is_err());
    assert_eq!(f.counts(), before);
    assert!(f.body(AutomationKind::Action, "new-a").value.is_none());
    f.apply(
        OwnerLibraryMutation::ImportProfile {
            profile: OwnerLibraryProfile {
                id: "p".into(),
                name: "Replacement".into(),
                description: "".into(),
            },
            entries: vec![entry("new-a", "new-e"), entry("extra-a", "extra-e")],
            templates: Some(vec![template("saved-template")]),
        },
        4,
    );
    assert_eq!(f.snapshot().0.packs[0].action_ids, ["new-a", "extra-a"]);
    assert_eq!(f.snapshot().0.templates.len(), 1);
    assert!(f.body(AutomationKind::Action, "old-a").value.is_some());
    f.apply(
        OwnerLibraryMutation::SwitchProfile {
            id: "default".into(),
        },
        5,
    );
    assert_eq!(
        f.body(AutomationKind::Action, "old-a").value.unwrap()["enabled"],
        true
    );
    assert_eq!(
        f.body(AutomationKind::Action, "new-a").value.unwrap()["enabled"],
        false
    );
}

#[test]
fn delete_profile_coalesces_cascades_and_prunes_absent_memberships() {
    let f = Fixture::new();
    f.apply(profile("p"), 1);
    f.apply(profile("other"), 2);
    f.apply(
        OwnerLibraryMutation::ApplyTemplate {
            entry: entry("a1", "deleted-event"),
            profile_id: "p".into(),
            additional_entries: Some(vec![entry("a2", "deleted-event2")]),
            templates: None,
        },
        3,
    );
    f.db.save_behavior_versioned("behavior_events",&json!({"id":"survivor","name":"Survivor","enabled":true,"actionIds":["a1","keep","a2","a1","already-absent"]}),Some("0"),BehaviorSave::Create).unwrap();
    let mut catalog = f.snapshot().0;
    catalog.packs[0].action_ids.push("already-absent".into());
    catalog.packs[1].action_ids = vec![];
    catalog.packs[1].event_ids = vec![];
    f.db.automation_library_legacy_set(
        "host",
        PACKS_KEY,
        &serde_json::to_string(&catalog.packs).unwrap(),
    )
    .unwrap();
    // The cascade must preserve trusted delegated identity rather than promote it.
    f.connection().execute("UPDATE behavior_provenance SET authority='delegated',principal_id='moderator',session_id='session' WHERE scope='event' AND resource_id='survivor'",[]).unwrap();
    let result = f.apply(OwnerLibraryMutation::DeleteProfile { id: "p".into() }, 4);
    assert_eq!(result.resource_versions.len(), 6); // catalog + two actions + three events.
    let survivor = f.body(AutomationKind::Event, "survivor");
    assert_eq!(survivor.resource_versions[0].revision, "2");
    assert_eq!(
        survivor.value.unwrap()["actionIds"],
        json!(["keep", "already-absent"])
    );
    assert_eq!(
        f.body(AutomationKind::Event, "deleted-event")
            .resource_versions[0]
            .revision,
        "2"
    );
    assert!(f.snapshot().0.packs[0].action_ids.is_empty());
    assert!(f.snapshot().0.packs[0].event_ids.is_empty());
    let authority:(String,String,i64)=f.connection().query_row("SELECT authority,principal_id,generation FROM behavior_provenance WHERE scope='event' AND resource_id='survivor'",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
    assert_eq!(authority, ("delegated".into(), "moderator".into(), 2));
    assert!(f.db.load_behavior_runtime_snapshot().is_ok());
}

#[test]
fn compatibility_catalog_write_rejects_cross_profile_duplicate_ownership_atomically() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    f.apply(profile("b"), 2);
    let before = f.snapshot();
    let mut packs = before.0.packs.clone();
    packs[0].action_ids.push("shared".into());
    packs[1].action_ids.push("shared".into());
    assert!(f
        .db
        .automation_library_legacy_set("host", PACKS_KEY, &serde_json::to_string(&packs).unwrap())
        .is_err());
    assert_eq!(f.snapshot().1, before.1);
    assert_eq!(f.snapshot().0, before.0);
}

#[test]
fn business_trigger_failures_roll_back_catalog_graph_authority_outbox_and_ledger() {
    for trigger in [
        "CREATE TRIGGER fail_library BEFORE INSERT ON control_resource_outbox WHEN NEW.scope='library' BEGIN SELECT RAISE(ABORT,'fixture'); END;",
        "CREATE TRIGGER fail_library BEFORE INSERT ON control_commands BEGIN SELECT RAISE(ABORT,'fixture'); END;",
    ] {
        let f = Fixture::new();
        let input = f.input(apply(entry("new-a", "new-e"), "default"));
        let before = f.counts();
        f.connection().execute_batch(trigger).unwrap();
        assert!(f.execute(&input, 1).is_err());
        assert_eq!(f.counts(), before);
        assert_eq!(f.snapshot().1, "0");
        assert_eq!(f.snapshot().0, OwnerLibraryCatalog::default());
    }
}

#[test]
fn replay_returns_immutable_original_receipt_before_new_catalog_or_source_checks() {
    let f = Fixture::new();
    let input = f.input(apply(entry("first-a", "first-e"), "default"));
    let (original, fresh) = f.execute(&input, 1).unwrap();
    assert!(fresh);
    let saved: String = f
        .connection()
        .query_row(
            "SELECT result_json FROM control_commands WHERE command_id=?1",
            [format!("owner-library-{:032x}", 1)],
            |row| row.get(0),
        )
        .unwrap();
    let proof: Value = serde_json::from_str(&saved).unwrap();
    assert_eq!(proof.as_object().unwrap().len(), 5);
    assert_eq!(proof["operation"], "apply-template");
    assert_eq!(proof["target"], "default");
    assert_eq!(proof["expectedRevision"], "0");
    assert_eq!(proof["receipt"], original.value);
    assert!(!saved.contains("private-source"));
    f.apply(profile("later"), 2);
    f.db.set_behavior_enabled_versioned("behavior_actions", "first-a", true, Some("1"))
        .unwrap();
    let counts = f.counts();
    let (replay, fresh) = f.execute(&input, 1).unwrap();
    assert!(!fresh);
    assert_eq!(replay.value, original.value);
    assert_eq!(replay.resource_versions, original.resource_versions);
    assert_eq!(f.counts(), counts);
    let mut corrupt = proof;
    corrupt["target"] = "other-profile".into();
    f.connection()
        .execute(
            "UPDATE control_commands SET result_json=?1 WHERE command_id=?2",
            params![corrupt.to_string(), format!("owner-library-{:032x}", 1)],
        )
        .unwrap();
    assert!(matches!(
        f.execute(&input, 1),
        Err(DatabaseError::Invalid(_))
    ));
    f.connection()
        .execute(
            "UPDATE control_commands SET result_json=?1 WHERE command_id=?2",
            params![saved, format!("owner-library-{:032x}", 1)],
        )
        .unwrap();
    let mut changed = input.clone();
    changed.mutation = profile("different-payload");
    assert!(matches!(
        f.execute(&changed, 1),
        Err(DatabaseError::CommandIdReused)
    ));
    f.connection()
        .execute(
            "UPDATE control_commands SET committed_at=0 WHERE command_id=?1",
            [format!("owner-library-{:032x}", 1)],
        )
        .unwrap();
    assert!(matches!(
        f.execute(&input, 1),
        Err(DatabaseError::CommandExpired)
    ));
    assert_eq!(f.counts(), counts);
}

#[test]
fn switch_preserves_delegated_provenance_and_invalidates_existing_approvals() {
    let f = Fixture::new();
    f.save(AutomationKind::Action, "approved");
    let db = f.connection();
    db.execute("UPDATE behavior_provenance SET authority='delegated',principal_id='moderator',session_id='session' WHERE scope='action' AND resource_id='approved'",[]).unwrap();
    db.execute("INSERT INTO behavior_execution_approvals(scope,resource_id,generation,state,policy_version,manifest_digest,binding_json,owner_principal_id,owner_session_id,approved_at,updated_at) VALUES ('action','approved',1,'active',1,?1,'{}','local-owner','local-owner',1,1)",["0".repeat(64)]).unwrap();
    db.execute("INSERT INTO behavior_execution_approval_dependencies(approval_scope,approval_id,position,definition_scope,definition_id,revision,provenance_generation,present) VALUES ('action','approved',0,'action','approved',1,1,1)",[]).unwrap();
    f.apply(
        OwnerLibraryMutation::SwitchProfile {
            id: "default".into(),
        },
        1,
    );
    let authority:(String,String,i64)=db.query_row("SELECT authority,principal_id,generation FROM behavior_provenance WHERE resource_id='approved'",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
    assert_eq!(authority, ("delegated".into(), "moderator".into(), 2));
    let approval:(String,i64)=db.query_row("SELECT state,generation FROM behavior_execution_approvals WHERE resource_id='approved'",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
    assert_eq!(approval, ("invalidated".into(), 2));
}

#[test]
fn missing_sidecars_or_unknown_catalog_scope_fail_closed_without_promoting_records() {
    for corrupt in [
        "DELETE FROM control_resource_versions WHERE scope='action'; DELETE FROM behavior_provenance WHERE scope='action';",
        "INSERT INTO control_resource_versions(kind,scope,resource_id,revision,deleted) VALUES ('automation','unknown','catalog',1,0);",
        "INSERT INTO control_resource_versions(kind,scope,resource_id,revision,deleted) VALUES ('automation','library','other',1,0);",
    ] {
        let f = Fixture::new();
        f.save(AutomationKind::Action, "record");
        let input = f.input(OwnerLibraryMutation::SwitchProfile {
            id: "default".into(),
        });
        f.connection().execute_batch(corrupt).unwrap();
        assert!(f.execute(&input, 1).is_err());
        assert_eq!(
            f.body(AutomationKind::Action, "record").value.unwrap()["enabled"],
            false
        );
        assert_eq!(
            f.connection()
                .query_row("SELECT revision FROM automation_library_catalog", [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert!(f.db.load_behavior_runtime_snapshot().is_err());
    }
    let f = Fixture::new();
    f.apply(profile("valid"), 1);
    assert!(f.db.load_behavior_runtime_snapshot().is_ok());
    f.connection()
        .execute(
            "UPDATE control_resource_versions SET deleted=1 WHERE scope='library'",
            [],
        )
        .unwrap();
    assert!(f.db.load_behavior_runtime_snapshot().is_err());
    assert!(f.db.automation_library_snapshot().is_err());
}

#[test]
fn compatibility_projection_is_canonical_and_all_pending_journals_block_changes() {
    let f = Fixture::new();
    f.apply(profile("a"), 1);
    let outboxes = f.counts().4;
    f.db.automation_library_legacy_set("host", ACTIVE_KEY, "a")
        .unwrap();
    assert_eq!(f.snapshot().1, "2");
    assert_eq!(f.counts().4, outboxes + 1);
    let state = f.db.automation_library_legacy_state().unwrap();
    assert_eq!(state[ACTIVE_KEY], "a");
    assert_eq!(
        serde_json::from_str::<Vec<OwnerLibraryPack>>(&state[PACKS_KEY]).unwrap(),
        f.snapshot().0.packs
    );
    f.db.automation_library_legacy_set("host", PACKS_KEY, "[]")
        .unwrap();
    assert_eq!(f.snapshot().0.active_id, "default");
    for table in [
        "owner_automation_adoptions",
        "owner_automation_approvals",
        "owner_automation_definitions",
        "owner_automation_library",
    ] {
        f.connection().execute(&format!("INSERT INTO {table}(command_id,pending,payload_json,updated_at) VALUES ('corrupt',1,'{{}}',1)"),[]).unwrap();
        let revision = f.snapshot().1;
        assert!(f
            .db
            .automation_library_legacy_set("host", TEMPLATES_KEY, "[]")
            .is_err());
        assert_eq!(f.snapshot().1, revision);
        f.connection()
            .execute(&format!("DELETE FROM {table}"), [])
            .unwrap();
    }
}

#[test]
fn full_universe_over_512_is_readable_and_switches_atomically() {
    let f = Fixture::new();
    f.db.ensure_automation_library().unwrap();
    let mut db = f.connection();
    let tx = db.transaction().unwrap();
    for serial in 0..600 {
        let id = format!("record-{serial:04}");
        tx.execute("INSERT INTO behavior_actions(id,name,enabled,payload_json,created_at,updated_at) VALUES (?1,?1,0,?2,1,1)",params![id,serde_json::to_string(&record(&id)).unwrap()]).unwrap();
        tx.execute("INSERT INTO control_resource_versions(kind,scope,resource_id,revision,deleted) VALUES ('automation','action',?1,1,0)",[&id]).unwrap();
        tx.execute("INSERT INTO behavior_provenance(scope,resource_id,authority,generation) VALUES ('action',?1,'owner',1)",[&id]).unwrap();
    }
    tx.commit().unwrap();
    assert_eq!(f.snapshot().2.resource_versions.len(), 600);
    let result = f.apply(
        OwnerLibraryMutation::SwitchProfile {
            id: "default".into(),
        },
        1,
    );
    assert_eq!(result.resource_versions.len(), 601);
    assert_eq!(
        f.body(AutomationKind::Action, "record-0599").value.unwrap()["enabled"],
        true
    );
}

#[test]
fn raw_source_admission_precedes_decode_and_oversized_toggle_rolls_back() {
    let f = Fixture::new();
    f.save(AutomationKind::Action, "large");
    let mut large = record("large");
    large["large"] = Value::String("x".repeat(256 * 1024));
    f.connection()
        .execute(
            "UPDATE behavior_actions SET payload_json=?1 WHERE id='large'",
            [large.to_string()],
        )
        .unwrap();
    // Existing source can still be reviewed, while every rewritten output has the stricter record limit.
    let input = f.input(OwnerLibraryMutation::SwitchProfile {
        id: "default".into(),
    });
    let counts = f.counts();
    assert!(matches!(
        f.execute(&input, 1),
        Err(DatabaseError::SnapshotTooLarge)
    ));
    assert_eq!(f.counts(), counts);
    assert_eq!(f.snapshot().1, "0");
    f.connection()
        .execute(
            "UPDATE behavior_actions SET payload_json=zeroblob(?1)",
            [i64::try_from(OWNER_LIBRARY_MAX_BYTES + 1).unwrap()],
        )
        .unwrap();
    assert!(matches!(
        f.db.automation_library_snapshot(),
        Err(DatabaseError::SnapshotTooLarge)
    ));
    let g = Fixture::new();
    g.db.ensure_automation_library().unwrap();
    g.connection()
        .execute(
            "UPDATE automation_library_catalog SET catalog_json=zeroblob(?1)",
            [i64::try_from(OWNER_LIBRARY_MAX_CATALOG_BYTES + 1).unwrap()],
        )
        .unwrap();
    assert!(matches!(
        g.db.automation_library_snapshot(),
        Err(DatabaseError::SnapshotTooLarge)
    ));
}

#[test]
fn fresh_graph_membership_uses_requested_profile_and_clears_never_created_ghosts() {
    let f = Fixture::new();
    f.apply(profile("other"), 1);
    let mut catalog = f.snapshot().0;
    catalog.packs[0].action_ids = vec!["fresh-a".into()];
    catalog.packs[0].event_ids = vec!["fresh-e".into()];
    f.db.automation_library_legacy_set(
        "host",
        PACKS_KEY,
        &serde_json::to_string(&catalog.packs).unwrap(),
    )
    .unwrap();
    f.apply(apply(entry("fresh-a", "fresh-e"), "default"), 2);
    assert!(f.snapshot().0.packs[0].action_ids.is_empty());
    assert!(f.snapshot().0.packs[0].event_ids.is_empty());
    f.apply(
        OwnerLibraryMutation::SwitchProfile {
            id: "default".into(),
        },
        3,
    );
    assert_eq!(
        f.body(AutomationKind::Action, "fresh-a").value.unwrap()["enabled"],
        true
    );
    assert_eq!(
        f.body(AutomationKind::Event, "fresh-e").value.unwrap()["enabled"],
        true
    );
}

#[test]
fn compatibility_catalog_outbox_has_exact_audit_classification_and_drains() {
    let f = Fixture::new();
    f.snapshot();
    f.db.automation_library_legacy_set("host", TEMPLATES_KEY, "[]")
        .unwrap();
    let pending = f.db.pending_coordination().unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].audit.method, "automation.library.apply");
    assert_eq!(pending[0].audit.resource.scope, "library");
    assert_eq!(pending[0].audit.resource.id, "catalog");
    f.db.acknowledge_coordination(std::slice::from_ref(&pending[0].token))
        .unwrap();
    assert!(f.db.pending_coordination().unwrap().is_empty());
    f.connection().execute("INSERT INTO control_resource_outbox(kind,scope,resource_id,revision,change,committed_at) VALUES ('automation','unknown','catalog',1,'library-updated',1)", []).unwrap();
    assert!(f.db.pending_coordination().is_err());
}

#[test]
fn generic_state_reads_skip_oversized_retained_legacy_source() {
    let f = Fixture::new();
    f.legacy("unrelated", "available");
    f.db.open(&f.db.points_path())
        .unwrap()
        .execute(
            "INSERT INTO app_state(key,value,updated_at) VALUES (?1,zeroblob(?2),1)",
            params![
                TEMPLATES_KEY,
                i64::try_from(OWNER_LIBRARY_MAX_CATALOG_BYTES + 1).unwrap()
            ],
        )
        .unwrap();
    assert!(f.db.automation_library_legacy_exists().unwrap());
    let state = f.db.load_app_state().unwrap();
    assert_eq!(state.len(), 1);
    assert_eq!(state["unrelated"], "available");
    assert!(matches!(
        f.db.ensure_automation_library(),
        Err(DatabaseError::SnapshotTooLarge)
    ));
    assert!(!f.db.automation_library_exists().unwrap());
}

#[test]
fn trusted_dynamic_snapshot_budget_rolls_back_new_effects_but_does_not_block_retained_replay() {
    let f = Fixture::new();
    let input = f.input(apply(entry("new-a", "new-e"), "default"));
    let command = CommandTransaction {
        principal_id: "local-owner".into(),
        session_id: "local-owner".into(),
        authorization: None,
        request: CommandRequest {
            command_id: format!("owner-library-{:032x}", 1),
            host_instance_id: input.host_instance_id.clone(),
            expected_revision: input.expected_revision.clone(),
        },
        current_instance_id: input.host_instance_id.clone(),
        max_ids_per_principal: 10_000,
    };
    let before = f.counts();
    assert!(matches!(
        f.db.execute_automation_library_command_with_budget(&input, &command, 32),
        Err(DatabaseError::SnapshotTooLarge)
    ));
    assert_eq!(f.counts(), before);
    assert_eq!(f.snapshot().1, "0");
    let (original, fresh) =
        f.db.execute_automation_library_command_with_budget(&input, &command, SNAPSHOT_BYTES)
            .unwrap();
    assert!(fresh);
    let counts = f.counts();
    let (replayed, fresh) =
        f.db.execute_automation_library_command_with_budget(&input, &command, 0)
            .unwrap();
    assert!(!fresh);
    assert_eq!(replayed.value, original.value);
    assert_eq!(replayed.resource_versions, original.resource_versions);
    assert_eq!(f.counts(), counts);
}

#[test]
fn sync_state_migrates_legacy_base_once_into_the_automation_database() {
    let f = Fixture::new();
    let key = "sync.automationLibrary.base";
    assert_eq!(
        f.db.automation_library_sync_state_load_or_migrate(key)
            .unwrap(),
        None
    );
    f.legacy(key, "{\"cursor\":7,\"records\":{}}");
    assert_eq!(
        f.db.automation_library_sync_state_load_or_migrate(key)
            .unwrap()
            .as_deref(),
        Some("{\"cursor\":7,\"records\":{}}")
    );
    f.legacy(key, "{\"cursor\":9}");
    assert_eq!(
        f.db.automation_library_sync_state_load_or_migrate(key)
            .unwrap()
            .as_deref(),
        Some("{\"cursor\":7,\"records\":{}}"),
        "the automation-database copy is authoritative after migration"
    );
}

#[test]
fn sync_state_advance_is_conditional_on_the_exact_library_write_counter() {
    let f = Fixture::new();
    f.snapshot();
    let version = f.db.automation_library_version().unwrap();
    assert!(!f
        .db
        .automation_library_sync_state_advance(version + 1, "{\"cursor\":1}")
        .unwrap());
    assert_eq!(
        f.db.automation_library_sync_state_load_or_migrate("missing")
            .unwrap(),
        None
    );
    assert!(f
        .db
        .automation_library_sync_state_advance(version, "{\"cursor\":1}")
        .unwrap());
    assert_eq!(
        f.db.automation_library_sync_state_load_or_migrate("missing")
            .unwrap()
            .as_deref(),
        Some("{\"cursor\":1}")
    );

    // Any behavior write moves the fence, even though the sync-state write
    // itself is metadata and does not.
    f.save(AutomationKind::Action, "fence-action");
    assert!(!f
        .db
        .automation_library_sync_state_advance(version, "{\"cursor\":2}")
        .unwrap());
    assert_eq!(
        f.db.automation_library_sync_state_load_or_migrate("missing")
            .unwrap()
            .as_deref(),
        Some("{\"cursor\":1}")
    );
}

#[test]
fn sync_batch_applies_records_and_catalog_in_one_fenced_transaction() {
    let f = Fixture::new();
    f.snapshot();
    let fence = f.db.automation_library_version().unwrap();
    let result =
        f.db.apply_automation_library_sync_batch(crate::db::AutomationLibrarySyncBatch {
            fence_version: fence,
            expected_catalog_revision: 0,
            catalog: Some(OwnerLibraryCatalog {
                packs: vec![OwnerLibraryPack {
                    id: "sync-profile".into(),
                    name: "Sync profile".into(),
                    description: "Owned by sync".into(),
                    event_ids: vec!["sync-event".into()],
                    action_ids: vec!["sync-action".into()],
                }],
                active_id: "sync-profile".into(),
                templates: Vec::new(),
            }),
            changes: vec![
                crate::db::AutomationLibrarySyncChange {
                    kind: AutomationKind::Action,
                    id: "sync-action".into(),
                    record: Some(record("sync-action")),
                },
                crate::db::AutomationLibrarySyncChange {
                    kind: AutomationKind::Event,
                    id: "sync-event".into(),
                    record: Some(json!({
                        "id":"sync-event",
                        "name":"Sync event",
                        "enabled":false,
                        "trigger":"test",
                        "actionIds":["sync-action"]
                    })),
                },
            ],
        })
        .unwrap();
    assert!(result.changed);
    assert!(result.local_version > fence);
    let (catalog, _, definitions, generations) = f.snapshot();
    assert_eq!(definitions.value["actions"][0]["id"], "sync-action");
    assert_eq!(definitions.value["events"][0]["id"], "sync-event");
    assert_eq!(catalog.active_id, "sync-profile");
    assert_eq!(catalog.packs[0].action_ids, ["sync-action"]);
    assert_eq!(generations.get("sync-profile"), Some(&1));
}

#[test]
fn sync_batch_rejects_a_stale_fence_before_writing() {
    let f = Fixture::new();
    f.snapshot();
    let fence = f.db.automation_library_version().unwrap();
    assert!(matches!(
        f.db.apply_automation_library_sync_batch(crate::db::AutomationLibrarySyncBatch {
            fence_version: fence + 1,
            expected_catalog_revision: 0,
            catalog: None,
            changes: vec![crate::db::AutomationLibrarySyncChange {
                kind: AutomationKind::Action,
                id: "stale-action".into(),
                record: Some(record("stale-action")),
            }],
        }),
        Err(DatabaseError::LibraryDefinitionConflict)
    ));
    let (_, _, definitions, _) = f.snapshot();
    assert_eq!(definitions.value["actions"].as_array().unwrap().len(), 0);
}

#[test]
fn sync_batch_rolls_back_every_record_when_a_later_write_fails() {
    let f = Fixture::new();
    f.snapshot();
    let fence = f.db.automation_library_version().unwrap();
    let result =
        f.db.apply_automation_library_sync_batch(crate::db::AutomationLibrarySyncBatch {
            fence_version: fence,
            expected_catalog_revision: 0,
            catalog: None,
            changes: vec![
                crate::db::AutomationLibrarySyncChange {
                    kind: AutomationKind::Action,
                    id: "rollback-action".into(),
                    record: Some(record("rollback-action")),
                },
                crate::db::AutomationLibrarySyncChange {
                    kind: AutomationKind::Event,
                    id: "rollback-event".into(),
                    // Missing `name`: the action write happens first in batch
                    // order and must disappear with the transaction.
                    record: Some(json!({"id":"rollback-event"})),
                },
            ],
        });
    assert!(result.is_err());
    let (_, _, definitions, _) = f.snapshot();
    assert_eq!(definitions.value["actions"].as_array().unwrap().len(), 0);
    assert_eq!(definitions.value["events"].as_array().unwrap().len(), 0);
    assert_eq!(f.db.automation_library_version().unwrap(), fence);
}

#[test]
fn sync_batch_rolls_back_record_writes_when_the_catalog_is_invalid() {
    let f = Fixture::new();
    f.snapshot();
    let fence = f.db.automation_library_version().unwrap();
    let result =
        f.db.apply_automation_library_sync_batch(crate::db::AutomationLibrarySyncBatch {
            fence_version: fence,
            expected_catalog_revision: 0,
            catalog: Some(OwnerLibraryCatalog {
                packs: Vec::new(),
                active_id: "missing-profile".into(),
                templates: Vec::new(),
            }),
            changes: vec![crate::db::AutomationLibrarySyncChange {
                kind: AutomationKind::Action,
                id: "catalog-rollback-action".into(),
                record: Some(record("catalog-rollback-action")),
            }],
        });
    assert!(result.is_err());
    let (_, _, definitions, _) = f.snapshot();
    assert_eq!(definitions.value["actions"].as_array().unwrap().len(), 0);
    assert_eq!(f.db.automation_library_version().unwrap(), fence);
}
