//! `live.history` read side: memory rings merged over the persisted store.
//!
//! The persisted writer lags realtime by at most one batch deadline, so the
//! union is deduplicated by `correlation_id` (memory wins: it is the same
//! payload) and sorted by capture time, newest first. Memory rings cover at
//! most the current host lifetime; disk reaches back across restarts within
//! the per-kind retention caps.
use super::{HistoryQuery, HistoryRow};
use crate::events::LiveHistoryFilter;
use crate::AppCore;
use serde_json::{json, Value};

fn history_query_to_filter(query: &HistoryQuery, limit: usize) -> LiveHistoryFilter {
    LiveHistoryFilter {
        creator: query.creator.clone(),
        kinds: query.kinds.clone(),
        author: query.author.clone(),
        text: query.text.clone(),
        since_ms: query.since_ms,
        until_ms: query.until_ms,
        limit,
    }
}

fn row_json(row: &HistoryRow) -> Value {
    let payload: Value =
        serde_json::from_str(&row.payload).unwrap_or_else(|_| json!({"unparseable": true}));
    json!({
        "id": format!("disk-{}", row.id),
        "at": row.at,
        "kind": row.kind,
        "author": row.author,
        "nickname": row.nickname,
        "creator": row.creator,
        "roomId": row.room_id,
        "correlationId": row.correlation_id,
        "suppressed": row.suppressed,
        "source": "disk",
        "event": payload,
    })
}

fn memory_row_json(entry: &crate::events::LiveHistoryMemoryEntry) -> Option<(i64, u64, Value)> {
    let correlation = entry
        .event
        .get("correlationId")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| format!("mem-{}-{}", entry.at, entry.cursor));
    let kind = entry
        .event
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or_default();
    Some((
        entry.at,
        entry.cursor,
        json!({
            "id": format!("mem-{}-{}", entry.cursor, entry.at),
            "at": entry.at,
            "kind": kind,
            "author": entry.event.get("author"),
            "nickname": entry.event.get("nickname"),
            "creator": entry.creator.clone().or_else(|| entry
                .event
                .get("creatorId")
                .and_then(Value::as_str)
                .map(str::to_owned)),
            "roomId": entry.event.get("roomId"),
            "correlationId": correlation,
            "suppressed": entry
                .event
                .get("suppressed")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            "source": "memory",
            "event": entry.event,
        }),
    ))
}

impl AppCore {
    /// Merged memory+disk history, newest first, capped at 500 rows. Memory
    /// always answers even without persistence; disk failures degrade to the
    /// memory window with a note instead of failing the investigation.
    pub fn live_history_investigate(&self, query: &HistoryQuery) -> Value {
        let limit = if query.limit == 0 {
            50
        } else {
            query.limit.clamp(1, 500)
        };
        let filter = history_query_to_filter(query, limit);
        let memory = self.events.live_history_memory(&filter);
        #[cfg(feature = "persistence")]
        let disk: Result<Vec<HistoryRow>, String> = {
            let mut disk_query = query.clone();
            disk_query.limit = limit;
            self.live_history_query(&disk_query)
                .map_err(|error| error.to_string())
        };
        #[cfg(not(feature = "persistence"))]
        let disk: Result<Vec<HistoryRow>, String> = Ok(Vec::new());

        let mut seen = std::collections::HashSet::new();
        let mut rows: Vec<(i64, u64, Value)> = Vec::new();
        for entry in &memory {
            if let Some((at, cursor, row)) = memory_row_json(entry) {
                if let Some(correlation) = row.get("correlationId").and_then(Value::as_str) {
                    if !seen.insert(correlation.to_owned()) {
                        continue;
                    }
                }
                rows.push((at, cursor, row));
            }
        }
        let mut disk_error: Option<String> = None;
        match disk {
            Ok(disk_rows) => {
                for row in &disk_rows {
                    if !seen.insert(row.correlation_id.clone()) {
                        continue;
                    }
                    rows.push((row.at, row.id as u64, row_json(row)));
                }
            }
            Err(error) => {
                disk_error = Some(error);
            }
        }
        rows.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
        rows.truncate(limit);
        let events: Vec<Value> = rows.into_iter().map(|(_, _, row)| row).collect();
        let (memory_depth, _) = self.events.live_history_memory_stats();
        let (mem_oldest, mem_newest) = self.events.live_history_memory_span();
        #[cfg(feature = "persistence")]
        let writer = self.events.live_history_writer_diagnostics();
        #[cfg(not(feature = "persistence"))]
        let writer: Option<super::WriterDiagnostics> = None;
        json!({
            "events": events,
            "coverage": {
                "memoryDepth": memory_depth,
                "memoryOldestAt": mem_oldest,
                "memoryNewestAt": mem_newest,
                "persisted": writer.as_ref().map(|d| d.written).unwrap_or(0),
                "dropped": writer.as_ref().map(|d| d.dropped).unwrap_or(0),
                "persistenceEnabled": cfg!(feature = "persistence"),
                "diskError": disk_error,
            }
        })
    }
}
