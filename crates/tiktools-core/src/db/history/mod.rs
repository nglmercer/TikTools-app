//! Bounded, per-kind-retained live event history backed by SQLite.
//!
//! Invariants:
//! - `correlation_id` is unique; replays are deduplicated by
//!   `INSERT OR IGNORE`, never by overwriting the stored payload.
//! - Retention is bounded twice: per `(creator, kind)` pair by
//!   [`kind_retention_cap`] and globally by [`GLOBAL_ROW_CAP`]. Eviction
//!   always removes the oldest rows (smallest `id`) first.
//! - `at` is a Unix timestamp in milliseconds supplied by the caller;
//!   this module never derives it from the local clock.

mod query;
mod read;
mod write;
pub mod writer;

pub(crate) use query::{history_stats, query_history};

use serde::{Deserialize, Serialize};

/// Schema for the live event history table and its indexes.
///
/// `CREATE ... IF NOT EXISTS` throughout makes application idempotent,
/// so it is safe to run against a fresh, empty, or existing database.
pub const HISTORY_SCHEMA: &str = "\
CREATE TABLE IF NOT EXISTS live_event_history (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  correlation_id TEXT NOT NULL,
  creator_unique_id TEXT NOT NULL,
  room_id TEXT,
  at INTEGER NOT NULL,
  kind TEXT NOT NULL,
  author TEXT,
  nickname TEXT,
  suppressed INTEGER NOT NULL DEFAULT 0,
  payload TEXT NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS idx_live_event_history_correlation_id
  ON live_event_history(correlation_id);
CREATE INDEX IF NOT EXISTS idx_live_event_history_creator_kind_id
  ON live_event_history(creator_unique_id, kind, id);
CREATE INDEX IF NOT EXISTS idx_live_event_history_at
  ON live_event_history(at);
";

/// Hard upper bound on rows retained across the whole history table.
pub const GLOBAL_ROW_CAP: i64 = 200_000;

/// Maximum rows retained for one `(creator, kind)` pair.
///
/// `chat` and `member` are high-volume, low-value-per-row kinds and get
/// larger budgets; every other kind, including unknown kinds emitted by
/// newer producers, falls back to the conservative default so a new kind
/// can never grow without bound.
pub fn kind_retention_cap(kind: &str) -> i64 {
    match kind {
        "gift" => 5000,
        "chat" => 20000,
        "like" => 5000,
        "member" => 10000,
        "social" => 5000,
        _ => 5000,
    }
}

/// One live event as submitted to the history writer.
///
/// `creator` is stored in the `creator_unique_id` column. `payload` is
/// the caller's serialized JSON representation of the event; this module
/// treats it as opaque text except for substring search.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryEventRecord {
    pub correlation_id: String,
    pub creator: String,
    pub room_id: Option<String>,
    /// Unix timestamp in milliseconds.
    pub at: i64,
    pub kind: String,
    pub author: Option<String>,
    pub nickname: Option<String>,
    pub suppressed: bool,
    pub payload: String,
}

/// Filters for a history query. Every `None`/empty filter matches all
/// rows; present filters combine conjunctively. `limit` is clamped to
/// `1..=500` by the query, so `HistoryQuery::default()` (limit 0)
/// returns a single newest row rather than an unbounded scan.
#[derive(Clone, Debug, Default)]
pub struct HistoryQuery {
    /// Exact creator match (`creator_unique_id`).
    pub creator: Option<String>,
    /// Kinds to include; empty means all kinds.
    pub kinds: Vec<String>,
    /// Case-insensitive substring matched against `author` or `nickname`.
    pub author: Option<String>,
    /// Case-insensitive substring matched against `payload`.
    pub text: Option<String>,
    /// Inclusive lower bound on `at` (Unix milliseconds).
    pub since_ms: Option<i64>,
    /// Inclusive upper bound on `at` (Unix milliseconds).
    pub until_ms: Option<i64>,
    pub limit: usize,
}

/// One stored history row, newest-first ordering applied by the query.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct HistoryRow {
    pub id: i64,
    pub correlation_id: String,
    pub creator: String,
    pub room_id: Option<String>,
    /// Unix timestamp in milliseconds.
    pub at: i64,
    pub kind: String,
    pub author: Option<String>,
    pub nickname: Option<String>,
    pub suppressed: bool,
    pub payload: String,
}

/// Table-wide history counters. `per_kind` is sorted by count
/// descending, with `kind` ascending as a deterministic tie-break.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HistoryStats {
    pub total_rows: i64,
    pub oldest_at: Option<i64>,
    pub newest_at: Option<i64>,
    pub per_kind: Vec<(String, i64)>,
}

/// Point-in-time counters from [`writer::LiveHistoryWriter`].
///
/// `queued` counts accepted records not yet written (in channel or in
/// the batch currently being committed); it returns to zero once a
/// flush completes. `dropped` counts records refused because the
/// channel was full — history is best-effort, so drops are counted
/// rather than treated as fatal.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct WriterDiagnostics {
    pub queued: u64,
    pub written: u64,
    pub batches: u64,
    pub failures: u64,
    pub dropped: u64,
    pub ready: bool,
}

/// Applies [`HISTORY_SCHEMA`] to `connection`.
///
/// Idempotent: running it on a database that already holds the table
/// and indexes is a no-op for existing rows.
pub(crate) fn ensure_history_schema(
    connection: &rusqlite::Connection,
) -> Result<(), rusqlite::Error> {
    connection.execute_batch(HISTORY_SCHEMA)
}

impl crate::AppCore {
    /// Disk-only history query used by the merged memory+disk read side
    /// (`read::live_history_investigate`). Opens the history database on
    /// demand and applies the schema first, so querying before the
    /// writer's first flush still works.
    pub fn live_history_query(
        &self,
        query: &HistoryQuery,
    ) -> Result<Vec<HistoryRow>, crate::control::OperationError> {
        let connection = rusqlite::Connection::open(self.db.live_history_path())
            .map_err(|error| crate::control::OperationError::internal(error.to_string()))?;
        ensure_history_schema(&connection)
            .map_err(|error| crate::control::OperationError::internal(error.to_string()))?;
        query_history(&connection, query)
            .map_err(|error| crate::control::OperationError::internal(error.to_string()))
    }

    /// Disk-only table-wide counters for health/diagnostics surfaces.
    pub fn live_history_stats(&self) -> Result<HistoryStats, crate::control::OperationError> {
        let connection = rusqlite::Connection::open(self.db.live_history_path())
            .map_err(|error| crate::control::OperationError::internal(error.to_string()))?;
        ensure_history_schema(&connection)
            .map_err(|error| crate::control::OperationError::internal(error.to_string()))?;
        history_stats(&connection)
            .map_err(|error| crate::control::OperationError::internal(error.to_string()))
    }
}
