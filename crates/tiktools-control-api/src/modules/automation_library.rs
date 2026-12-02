//! Owner library transactions keep graph/catalog writes and original outcomes together.
use crate::{
    error::ApiError, registry::ConcurrencyStrategy, router::ControlRouter, RequestContext,
    RequestMetadata,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tiktools_core::collaboration::Versioned;
pub use tiktools_core::control::{
    owner_library_command_hash, owner_library_definition_digest, owner_library_digest,
    owner_library_versions_digest, validate_owner_library_history_query,
    validate_owner_library_profile_review, validate_owner_library_submit, LibrarySyncResult,
    OwnerLibraryAcknowledgement, OwnerLibraryCatalog, OwnerLibraryCloudProvenance,
    OwnerLibraryCommandPhase, OwnerLibraryCommandStatus, OwnerLibraryEntry,
    OwnerLibraryHistoryEntry, OwnerLibraryHistoryPage, OwnerLibraryHistoryPayloadState,
    OwnerLibraryHistoryQuery, OwnerLibraryIntent, OwnerLibraryMutation, OwnerLibraryOperation,
    OwnerLibraryOutcome, OwnerLibraryPack, OwnerLibraryProfile, OwnerLibraryProfileReview,
    OwnerLibraryProfileReviewState, OwnerLibraryReceipt, OwnerLibraryRecord,
    OwnerLibraryRecordOperation, OwnerLibraryReviewUnknown, OwnerLibrarySnapshot,
    OwnerLibraryState, OwnerLibrarySubmission, OwnerLibrarySubmit, OWNER_LIBRARY_MAX_BYTES,
    OWNER_LIBRARY_MAX_CATALOG_BYTES, OWNER_LIBRARY_MAX_RECORDS,
};

#[derive(Default, Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OwnerLibraryEmpty {}

fn owner(context: RequestContext, meta: Option<RequestMetadata>) -> Result<(), ApiError> {
    if !matches!(context, RequestContext::LocalOwner) {
        return Err(crate::context::forbidden());
    }
    if meta.is_some_and(|meta| {
        meta.command_id.is_some()
            || meta.host_instance_id.is_some()
            || meta.expected_revision.is_some()
    }) {
        return Err(ApiError::invalid_params(
            "native owner library coordinator chooses command metadata",
        ));
    }
    Ok(())
}

pub fn register(router: &mut ControlRouter) {
    router.register_versioned::<OwnerLibraryEmpty, OwnerLibrarySnapshot, _, _>(
        "automation.library.snapshot",
        "Coherent Owner graph, profile and custom template catalog with its reviewed digest",
        false,
        |core, context, _, meta| async move {
            owner(context, meta)?;
            super::blocking_task("automation.library.snapshot", move || {
                core.owner_library_snapshot()
            })
            .await?
            .map(|state| Versioned::new(state, Vec::new()))
            .map_err(ApiError::from)
        },
    );
    router.register_versioned::<OwnerLibraryHistoryQuery, OwnerLibraryHistoryPage, _, _>(
        "automation.library.history",
        "Owner-only scoped automation profile history with exact generation and bounded paging",
        false,
        |core, context, params, meta| async move {
            owner(context, meta)?;
            validate_owner_library_history_query(&params).map_err(ApiError::from)?;
            super::blocking_task("automation.library.history", move || {
                core.owner_library_history(params)
            })
            .await?
            .map(|page| Versioned::new(page, Vec::new()))
            .map_err(ApiError::from)
        },
    );
    router.register_versioned::<OwnerLibraryEmpty, OwnerLibraryState, _, _>(
        "automation.library.get",
        "Owner-only pending library intent and recent metadata outcomes",
        false,
        |core, context, _, meta| async move {
            owner(context, meta)?;
            super::blocking_task("automation.library.get", move || core.owner_library_state())
                .await?
                .map(|state| Versioned::new(state, Vec::new()))
                .map_err(ApiError::from)
        },
    );
    router.register_versioned::<OwnerLibraryProfileReview, OwnerLibraryProfileReviewState, _, _>(
        "automation.library.review_scope",
        "Advance one exact host/profile/generation review watermark without touching records",
        true,
        |core, context, params, meta| async move {
            owner(context, meta)?;
            validate_owner_library_profile_review(&params).map_err(ApiError::from)?;
            super::blocking_task("automation.library.review_scope", move || {
                core.owner_library_mark_reviewed(params)
            })
            .await?
            .map(|state| Versioned::new(state, Vec::new()))
            .map_err(ApiError::from)
        },
    );
    router.register_versioned::<OwnerLibrarySubmit, OwnerLibrarySubmission, _, _>(
        "automation.library.submit",
        "One durable Owner graph/catalog transaction bound to its reviewed library snapshot",
        true,
        |core, context, params, meta| async move {
            owner(context, meta)?;
            super::blocking_task("automation.library.submit", move || {
                core.owner_library_submit(params)
            })
            .await?
            .map(|state| Versioned::new(state, Vec::new()))
            .map_err(ApiError::from)
        },
    );
    router.register_versioned::<OwnerLibrarySubmit, OwnerLibrarySubmission, _, _>(
        "automation.library.enqueue",
        "Durably admit one Owner graph/catalog transaction and complete it asynchronously",
        true,
        |core, context, params, meta| async move {
            owner(context, meta)?;
            super::blocking_task("automation.library.enqueue", move || {
                core.owner_library_enqueue(params)
            })
            .await?
            .map(|state| Versioned::new(state, Vec::new()))
            .map_err(ApiError::from)
        },
    );
    router.register_versioned::<OwnerLibraryEmpty, OwnerLibraryState, _, _>(
        "automation.library.resolve",
        "Read the original library outcome without source or another dispatch",
        true,
        |core, context, _, meta| async move {
            owner(context, meta)?;
            super::blocking_task("automation.library.resolve", move || {
                core.owner_library_resolve()
            })
            .await?
            .map(|state| Versioned::new(state, Vec::new()))
            .map_err(ApiError::from)
        },
    );
    router.register_versioned::<OwnerLibraryReviewUnknown, OwnerLibraryState, _, _>(
        "automation.library.review_unknown",
        "Archive explicitly reviewed uncertainty for the original Owner library command",
        true,
        |core, context, params, meta| async move {
            owner(context, meta)?;
            super::blocking_task("automation.library.review_unknown", move || {
                core.owner_library_review_unknown(params)
            })
            .await?
            .map(|state| Versioned::new(state, Vec::new()))
            .map_err(ApiError::from)
        },
    );
    router.register_versioned::<OwnerLibraryEmpty, serde_json::Value, _, _>(
        "automation.library.sync.now",
        "Synchronize the Owner automation library with Cloud now",
        true,
        |core, context, _, meta| async move {
            owner(context, meta)?;
            let result = core
                .automation_library_sync_now()
                .await
                .map_err(ApiError::from)?;
            let value = serde_json::to_value(result)
                .map_err(|error| ApiError::internal(error.to_string()))?;
            Ok(Versioned::new(value, Vec::new()))
        },
    );
    router.register_versioned::<OwnerLibraryEmpty, serde_json::Value, _, _>(
        "automation.library.sync.replace_unreadable",
        "Replace an unreadable Cloud library record with this device's library",
        true,
        |core, context, _, meta| async move {
            owner(context, meta)?;
            let result = core
                .automation_library_sync_replace_unreadable()
                .await
                .map_err(ApiError::from)?;
            let value = serde_json::to_value(result)
                .map_err(|error| ApiError::internal(error.to_string()))?;
            Ok(Versioned::new(value, Vec::new()))
        },
    );
    for name in [
        "automation.library.snapshot",
        "automation.library.get",
        "automation.library.history",
        "automation.library.review_scope",
        "automation.library.submit",
        "automation.library.enqueue",
        "automation.library.resolve",
        "automation.library.review_unknown",
        "automation.library.sync.now",
        "automation.library.sync.replace_unreadable",
    ] {
        router.set_remote_policy(name, crate::policy::RemotePolicy::Deny);
    }
    for name in [
        "automation.library.review_scope",
        "automation.library.submit",
        "automation.library.enqueue",
        "automation.library.resolve",
        "automation.library.review_unknown",
        "automation.library.sync.now",
        "automation.library.sync.replace_unreadable",
    ] {
        router.set_concurrency(name, ConcurrencyStrategy::ExclusiveTransition);
    }
    router.set_flags("automation.library.submit", true, false);
    router.set_flags("automation.library.enqueue", true, false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_routes_keep_host_owned_identity_and_classify_mutations() {
        for meta in [
            RequestMetadata {
                command_id: Some("chosen".into()),
                ..Default::default()
            },
            RequestMetadata {
                host_instance_id: Some("chosen".into()),
                ..Default::default()
            },
            RequestMetadata {
                expected_revision: Some("0".into()),
                ..Default::default()
            },
        ] {
            assert!(owner(RequestContext::LocalOwner, Some(meta)).is_err());
        }
        assert!(owner(RequestContext::LocalOwner, None).is_ok());
        let mut router = ControlRouter::new();
        register(&mut router);
        assert_eq!(router.metadata().len(), 10);
        for method in router.metadata() {
            let mutation = !matches!(
                method.name.as_str(),
                "automation.library.snapshot"
                    | "automation.library.get"
                    | "automation.library.history"
            );
            assert_eq!(method.side_effect, mutation);
            assert_eq!(
                method.concurrency,
                mutation.then_some(ConcurrencyStrategy::ExclusiveTransition)
            );
            assert_eq!(
                method.destructive,
                method.name == "automation.library.submit"
                    || method.name == "automation.library.enqueue"
            );
            assert!(!method.durable_commands);
        }
    }
}
