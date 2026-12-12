//! Real direct and IPC library calls preserve reviewed snapshots and original receipts.
mod support;

use serde_json::{json, Value};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tiktools_client::{
    automation_library::{OwnerLibrarySnapshot, OwnerLibrarySubmit},
    ControlApi, TikToolsClient,
};
use tiktools_core::{control::AutomationKind, AppCore};

// libtest can run both cases in one process. Host setup sets environment
// variables, so only one fixture may be active at a time in that process.
static HOST_FIXTURE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn input(snapshot: &OwnerLibrarySnapshot, mutation: Value) -> OwnerLibrarySubmit {
    serde_json::from_value(json!({
        "mutation": mutation,
        "expectedRevision": snapshot.revision,
        "definitionDigest": snapshot.definition_digest,
        "hostId": snapshot.host_id,
        "hostInstanceId": snapshot.host_instance_id,
    }))
    .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn direct_sdk_preserves_large_owner_transactions_and_metadata_only_recovery() {
    let _fixture = HOST_FIXTURE.lock().await;
    let temporary = tempfile::tempdir().unwrap();
    let core = support::native_host_core(&temporary.path().join("home"));
    let client = TikToolsClient::direct(Arc::new(ControlApi::new(core.clone())));
    assert_large_transaction(&client, &core).await;

    // A preexisting Owner body can exceed the limit for new source writes.
    core.automation_create(
        AutomationKind::Action,
        json!({
            "id": "legacy-large",
            "name": "Legacy source",
            "enabled": false,
            "typeId": "core.log",
            "config": {"message": "x".repeat(300_000)},
        }),
    )
    .unwrap();
    let snapshot = client.automation_library_snapshot().await.unwrap();
    assert!(snapshot.definitions["actions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|row| row["id"] == "legacy-large"));
    core.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ipc_sdk_preserves_large_owner_transactions_and_metadata_only_recovery() {
    let _fixture = HOST_FIXTURE.lock().await;
    let temporary = tempfile::tempdir().unwrap();
    let support::IpcHost { core, api, server } =
        support::start_ipc_host(temporary.path(), "library-sdk").await;
    // Only the serving task needs the API handle for this case.
    drop(api);
    let client = tokio::time::timeout(Duration::from_secs(5), TikToolsClient::connect())
        .await
        .unwrap()
        .unwrap();
    assert_large_transaction(&client, &core).await;
    core.shutdown().await;
    server.abort();
    let _ = server.await;
}

async fn assert_large_transaction(client: &TikToolsClient, core: &AppCore) {
    const PROFILE_ID: &str = "sdk-profile";
    const EVENT_ID: &str = "sdk-event";

    // Enqueue profile creation so both clients prove the worker received it.
    let snapshot = client.automation_library_snapshot().await.unwrap();
    let accepted = client
        .automation_library_enqueue(input(
            &snapshot,
            json!({"operation": "create-profile", "id": PROFILE_ID, "name": "SDK profile", "description": ""}),
        ))
        .await
        .unwrap();
    assert!(accepted.acknowledgement.is_none());
    let command = accepted.state.pending.unwrap().command_id;
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        assert!(Instant::now() < deadline, "library worker timed out");
        let state = client.automation_library_get().await.unwrap();
        if state.pending.is_none() {
            assert_eq!(state.recent[0].intent.command_id, command);
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    // Each transport crosses the ordinary request and snapshot byte limits.
    let snapshot = client.automation_library_snapshot().await.unwrap();
    let actions: Vec<_> = (0..8)
        .map(|index| {
            json!({
                "id": format!("sdk-action-{index}"), "name": "Large SDK action",
                "enabled": false, "typeId": "core.log",
                "config": {
                    "message": "s".repeat(170_000), "large": u64::MAX, "float": 1.0,
                    "tiny": 0.000001, "bigFloat": 1e21, "": "bmp", "𐀀": "supplementary",
                },
            })
        })
        .collect();
    let action_ids: Vec<_> = actions.iter().map(|action| action["id"].clone()).collect();
    let entry = json!({
        "actions": actions,
        "event": {
            "id": EVENT_ID, "name": "SDK event", "enabled": false,
            "trigger": "tiktok.chat", "filters": [], "actionIds": action_ids,
        },
    });
    let request = input(
        &snapshot,
        json!({"operation": "apply-template", "entry": entry, "profileId": PROFILE_ID}),
    );
    assert!(serde_json::to_vec(&request).unwrap().len() > tiktools_control_api::MAX_REQUEST_BYTES);
    let result = client.automation_library_submit(request).await.unwrap();
    let ack = result.acknowledgement.unwrap();
    assert_eq!(ack.resource_versions[0].scope, "library");
    assert_eq!(ack.resource_versions.len(), 10);
    let original = ack.command.command_id;
    let snapshot = client.automation_library_snapshot().await.unwrap();
    assert!(serde_json::to_vec(&snapshot).unwrap().len() > tiktools_control_api::MAX_REQUEST_BYTES);
    let source = snapshot.definitions["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == "sdk-action-0")
        .unwrap();
    assert_eq!(source["config"]["large"], json!(u64::MAX));

    // Recovery returns the original receipt while preserving a later edit.
    let mut newer = core
        .automation_get(AutomationKind::Event, EVENT_ID)
        .unwrap();
    newer["name"] = json!("Newer Owner edit");
    core.automation_update(AutomationKind::Event, EVENT_ID, newer)
        .unwrap();
    let recovered = client.automation_library_resolve().await.unwrap();
    assert_eq!(recovered.recent[0].intent.command_id, original);
    assert!(!serde_json::to_string(&recovered)
        .unwrap()
        .contains("Large SDK action"));
    assert_eq!(
        core.automation_get(AutomationKind::Event, EVENT_ID)
            .unwrap()["name"],
        "Newer Owner edit"
    );
}
