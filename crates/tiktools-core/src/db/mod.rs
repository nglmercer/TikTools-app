//! Database ownership boundary.
//!
//! The Rust host reserves the existing filenames and paths in every build.
//! The `persistence` feature adds rusqlite schema initialization and the
//! conservative record helpers used by the desktop binary.

#[cfg(feature = "persistence")]
mod analytics;
#[cfg(feature = "persistence")]
pub mod history;
#[cfg(feature = "persistence")]
mod sqlite;
#[cfg(feature = "persistence")]
pub(crate) use analytics::writer::{AnalyticsWrite, AnalyticsWriter};

#[cfg(all(test, feature = "persistence"))]
pub(crate) use sqlite::test_templates;
#[cfg(all(test, not(feature = "persistence")))]
pub(crate) mod test_templates {
    //! Non-persistence builds have no databases to template; fixtures still
    //! need the same isolated directory layout `materialize` provides.
    use std::path::Path;

    use crate::paths::AppPaths;

    pub(crate) fn materialize(root: &Path) -> AppPaths {
        let paths = AppPaths {
            data: root.join("data"),
            plugins: root.join("plugins"),
            plugin_data: root.join("plugin-data"),
            builtin_plugins: root.join("absent"),
            development_plugins: None,
            logs: root.join("logs"),
            temp: root.join("temp"),
            root: root.to_path_buf(),
        };
        paths.ensure_directories().unwrap();
        paths
    }

    pub(crate) fn prime(_paths: &AppPaths) {}
}
#[cfg(feature = "persistence")]
pub(crate) use sqlite::validate_owner_approval_input;
#[cfg(feature = "persistence")]
pub(crate) use sqlite::validate_owner_definition_input;
#[cfg(feature = "persistence")]
pub(crate) use sqlite::ActionClaimOutcome;
#[cfg(feature = "persistence")]
pub use sqlite::DatabaseError;
#[cfg(all(feature = "persistence", feature = "cloud-auth"))]
pub(crate) use sqlite::PluginCutoverSource;
#[cfg(all(feature = "persistence", any(test, feature = "cloud-auth")))]
pub(crate) use sqlite::{AutomationLibrarySyncBatch, AutomationLibrarySyncChange};
#[cfg(feature = "persistence")]
pub(crate) use sqlite::{
    BehaviorApprovalActivation, BehaviorApprovalBinding, BehaviorApprovalEnableState,
    BehaviorApprovalSnapshot,
};
#[cfg(feature = "persistence")]
pub(crate) use sqlite::{BehaviorAuthority, BehaviorRuntimeAuthority, BehaviorSave};
#[cfg(feature = "persistence")]
pub(crate) use sqlite::{CommandDatabase, CommandTransaction};
#[cfg(feature = "persistence")]
pub(crate) use sqlite::{CompetitionActivation, CompetitionActivationTarget};
#[cfg(feature = "persistence")]
pub(crate) use sqlite::{CompetitionExecutionAdmission, CompetitionExecutionFence};
#[cfg(feature = "persistence")]
pub(crate) use sqlite::{DeliveryToken, PendingDelivery};
#[cfg(all(feature = "persistence", feature = "native-tiktok"))]
pub(crate) use sqlite::{GiftInput, GiftOutcome, ScoredInput, ScoredOutcome};
#[cfg(all(feature = "persistence", feature = "cloud-auth"))]
pub(crate) use sqlite::{LocalPluginSyncIntent, PluginSyncOutboxEntry, UntrackedPluginReview};
#[cfg(all(
    feature = "persistence",
    feature = "plugin-install",
    feature = "cloud-auth"
))]
pub(crate) use sqlite::{PackageMutationIntent, PackageMutationKind, PackageMutationPhase};
#[cfg(all(feature = "persistence", feature = "cloud-auth"))]
pub(crate) use sqlite::{PluginApplyIntent, PluginApplyPhase, PluginApplyReason};

#[cfg(feature = "persistence")]
pub use analytics::{
    utc_day, AnalyticsAudience, AnalyticsDayRow, AnalyticsEventRecord, AnalyticsSessionRow,
    AnalyticsSummaryData, AnalyticsTopViewer, AnalyticsTotals,
};

use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::paths::AppPaths;

#[derive(Debug, Clone)]
pub struct DatabaseManager {
    paths: AppPaths,
    /// Serializes every multi-statement write transaction against the points
    /// database within this process. The owned points writer thread, the
    /// synchronous points commands, approved adjustments, coordination
    /// acknowledgements and the gift-catalog ingest each open their own
    /// connection and BEGIN IMMEDIATE transaction; without an in-process
    /// gate they fight over SQLite's single write lock and surface as
    /// SQLITE_BUSY batch failures even though every holder is local and
    /// brief. Clones share the gate; separate managers (e.g. a reopened
    /// fixture) still rely on SQLite busy-timeout, as do other processes.
    #[cfg(feature = "persistence")]
    points_write_lock: std::sync::Arc<std::sync::Mutex<()>>,
}

impl DatabaseManager {
    pub fn new(paths: AppPaths) -> Self {
        migrate_legacy_databases(&paths);
        let manager = Self {
            paths,
            #[cfg(feature = "persistence")]
            points_write_lock: std::sync::Arc::new(std::sync::Mutex::new(())),
        };
        #[cfg(feature = "persistence")]
        if let Err(error) = manager.initialize_schema() {
            tracing::warn!(%error, "could not initialize Rust SQLite schemas");
        }
        manager
    }

    pub fn paths(&self) -> &AppPaths {
        &self.paths
    }

    /// Takes the in-process points-write gate. Re-locks on poison: a panicked
    /// holder must not wedge every later points write. Hold only across one
    /// points-database write transaction (BEGIN IMMEDIATE .. commit); never
    /// acquire it while already holding it.
    #[cfg(feature = "persistence")]
    pub(crate) fn lock_points_writers(&self) -> std::sync::MutexGuard<'_, ()> {
        self.points_write_lock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn points_path(&self) -> std::path::PathBuf {
        self.paths.points_database()
    }

    pub fn automation_path(&self) -> std::path::PathBuf {
        self.paths.automation_database()
    }

    pub fn analytics_path(&self) -> std::path::PathBuf {
        self.paths.analytics_database()
    }

    pub fn live_history_path(&self) -> std::path::PathBuf {
        self.paths.live_history_database()
    }
}

/// Preserve the current TypeScript migration behavior: a legacy checkout may
/// still have `./data/*.db`, while a compiled Rust application writes under
/// the platform app-data directory. Existing destination files are never
/// overwritten.
fn migrate_legacy_databases(paths: &AppPaths) {
    for file_name in ["tiktok-points.db", "tiktok-automation.db"] {
        let legacy = PathBuf::from("data").join(file_name);
        let target = paths.data.join(file_name);
        if same_path(&legacy, &target) || target.exists() || !legacy.is_file() {
            continue;
        }
        if let Err(error) =
            fs::create_dir_all(&paths.data).and_then(|_| fs::copy(&legacy, &target).map(|_| ()))
        {
            tracing::warn!(%error, source = %legacy.display(), destination = %target.display(), "could not migrate legacy database");
            continue;
        }
        for suffix in ["-wal", "-shm"] {
            let legacy_sidecar = PathBuf::from(format!("{}{}", legacy.display(), suffix));
            let target_sidecar = PathBuf::from(format!("{}{}", target.display(), suffix));
            if legacy_sidecar.is_file() && !target_sidecar.exists() {
                if let Err(error) = fs::copy(&legacy_sidecar, &target_sidecar) {
                    tracing::warn!(%error, source = %legacy_sidecar.display(), destination = %target_sidecar.display(), "could not migrate SQLite sidecar");
                }
            }
        }
        tracing::info!(source = %legacy.display(), destination = %target.display(), "migrated legacy database");
    }
}

fn same_path(left: &Path, right: &Path) -> bool {
    let left = fs::canonicalize(left).unwrap_or_else(|_| left.to_path_buf());
    let right = fs::canonicalize(right).unwrap_or_else(|_| right.to_path_buf());
    if cfg!(target_os = "windows") {
        left.to_string_lossy()
            .eq_ignore_ascii_case(&right.to_string_lossy())
    } else {
        left == right
    }
}
