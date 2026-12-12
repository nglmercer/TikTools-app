//! SQLite schema and conservative persistence helpers.
//!
//! Domain payloads that have not yet gained a Rust type stay as JSON so an
//! existing database can be opened without a destructive migration.

/// `synchronous` level applied to every SQLite connection. Tests run with
/// `OFF`: process-death tests kill the process, not the OS, so committed
/// transactions still survive in the page cache while each commit skips the
/// ~40ms fsync that dominates fixture and runtime-write latency.
///
/// `TIKTOOLS_SQLITE_SYNCHRONOUS=OFF|NORMAL|FULL` overrides the default so
/// integration tests in other crates — which link this library without
/// `cfg(test)` — get the same fast path when the test runner exports it.
pub(crate) fn sqlite_synchronous() -> &'static str {
    use std::sync::OnceLock;
    static LEVEL: OnceLock<&'static str> = OnceLock::new();
    LEVEL.get_or_init(
        || match std::env::var("TIKTOOLS_SQLITE_SYNCHRONOUS").as_deref() {
            Ok("OFF") | Ok("off") => "OFF",
            Ok("NORMAL") | Ok("normal") => "NORMAL",
            Ok("FULL") | Ok("full") => "FULL",
            _ => {
                if cfg!(test) {
                    "OFF"
                } else {
                    "FULL"
                }
            }
        },
    )
}

/// Applies [`sqlite_synchronous`] to one connection. Every writer calls this
/// right after opening so the durability policy has a single source.
pub(crate) fn apply_synchronous(db: &rusqlite::Connection) -> rusqlite::Result<()> {
    db.execute_batch(&format!("PRAGMA synchronous={};", sqlite_synchronous()))
}

/// The hot WAL points writer keeps `NORMAL` in production (checkpoint-only
/// fsyncs) but follows the test override like every other connection.
pub(crate) fn sqlite_points_synchronous() -> &'static str {
    if sqlite_synchronous() == "OFF" {
        "OFF"
    } else {
        "NORMAL"
    }
}

mod aggregations;
mod automation_library;
mod behavior;
#[cfg(any(test, feature = "cloud-auth"))]
pub(crate) use behavior::library::{AutomationLibrarySyncBatch, AutomationLibrarySyncChange};
pub(crate) use behavior::{
    BehaviorApprovalActivation, BehaviorApprovalBinding, BehaviorApprovalEnableState,
    BehaviorApprovalSnapshot,
};
pub(crate) use behavior::{BehaviorAuthority, BehaviorRuntimeAuthority, BehaviorSave};
mod commands;
mod delivery;
mod effects;
pub(crate) use delivery::{DeliveryToken, PendingDelivery};
mod competitions;
pub(crate) use commands::{CommandDatabase, CommandTransaction};
pub(crate) use competitions::{CompetitionActivation, CompetitionActivationTarget};
#[cfg(any(test, feature = "native-tiktok"))]
mod gift_accounting;
pub(crate) use competitions::ActionClaimOutcome;
pub(crate) use competitions::{CompetitionExecutionAdmission, CompetitionExecutionFence};
#[cfg(feature = "native-tiktok")]
pub(crate) use competitions::{GiftInput, GiftOutcome, ScoredInput, ScoredOutcome};
mod meta;
mod owner_adoption;
mod owner_approval;
mod runtime_variables;
pub(crate) use owner_approval::validate_owner_approval_input;
mod owner_definition;
mod owner_journal_values;
mod owner_library;
mod plugin_apply_quarantine;
#[cfg(feature = "cloud-sync")]
#[allow(dead_code)] // Native cutover preview is not yet exposed to the UI.
mod plugin_cutover;
pub(crate) use owner_definition::validate_owner_definition_input;
#[cfg(feature = "cloud-sync")]
pub(crate) use plugin_cutover::PluginCutoverSource;
#[allow(dead_code)] // Storage only, not yet wired to product package operations.
mod plugin_package_guard;
#[cfg(all(feature = "plugin-install", feature = "cloud-auth"))]
pub(crate) use plugin_package_guard::{
    PackageMutationIntent, PackageMutationKind, PackageMutationPhase,
};
#[cfg(feature = "cloud-sync")]
// The transactional storage boundary is not exposed to the product until the
// coordinator can enforce draining and identity/session authorization.
#[allow(dead_code)]
mod plugin_sync;
#[cfg(feature = "cloud-sync")]
// Storage only: product activation still needs coordinator/session fencing.
#[allow(dead_code)]
mod plugin_sync_apply;
mod points;
#[cfg(feature = "cloud-sync")]
pub(crate) use plugin_sync_apply::{PluginApplyIntent, PluginApplyPhase, PluginApplyReason};
#[cfg(feature = "cloud-sync")]
#[allow(dead_code)]
mod plugin_sync_rebase;
#[cfg(feature = "cloud-sync")]
pub(crate) use plugin_sync::{LocalPluginSyncIntent, PluginSyncOutboxEntry, UntrackedPluginReview};
pub(in crate::db) mod schema;
#[cfg(test)]
pub(crate) mod test_templates;
#[cfg(test)]
mod tests;
mod util;
mod workflows;

use thiserror::Error;

pub(super) use super::DatabaseManager;

#[derive(Debug, Error)]
pub enum DatabaseError {
    #[error("an owner authority transition is unresolved")]
    OwnerAdoptionPending,
    #[error("automation definitions changed; review the library again")]
    LibraryDefinitionConflict,
    #[error("points currency changed; review the current label")]
    CurrencyChanged,
    #[error("SQLite error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("stored JSON is invalid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("stored record is invalid: {0}")]
    Invalid(String),
    #[error("resource revision changed; reload before saving")]
    RevisionConflict(crate::collaboration::ResourceVersion),
    #[error("record does not exist")]
    NotFound,
    #[error("command ID was already used for a different operation")]
    CommandIdReused,
    #[error("command outcome expired; the historical outcome is unknown")]
    CommandExpired,
    #[error("host restarted; refresh the connection before sending a new command")]
    HostRestarted,
    #[error("command history capacity reached")]
    CommandCapacity,
    #[error("external effect history capacity reached; retained identities cannot be removed")]
    EffectCapacity,
    #[error("external effect identity was already used with different semantics")]
    EffectIdentityReused,
    #[error("external effect state or host instance changed; no replay is permitted")]
    EffectStateChanged,
    #[error("points writer is unavailable or has unresolved durability failures")]
    PointsWriterUnavailable,
    #[error("command ledger identity is ambiguous")]
    CommandLedgerInvalid,
    #[error("stored points state or outcome is invalid")]
    PointsStateInvalid,
    #[error("command authorization changed: {0}")]
    CommandAuthorization(#[source] crate::collaboration::Error),
    #[error("workflow snapshot exceeds its bounded budget")]
    SnapshotTooLarge,
}

impl DatabaseError {
    /// Preserve SQLite's extended reason for diagnostics (BUSY, LOCKED,
    /// BUSY_SNAPSHOT, IOERR, etc.) without logging SQL or row contents.
    pub(crate) fn sqlite_extended_code(&self) -> Option<i32> {
        match self {
            Self::Sql(rusqlite::Error::SqliteFailure(error, _)) => Some(error.extended_code),
            _ => None,
        }
    }
}
