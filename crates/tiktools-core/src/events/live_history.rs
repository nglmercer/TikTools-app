//! Investigation-oriented live event history: per-kind memory rings shared
//! by every host build. The feed journal backing
//! `ui.feed.backfill` is deliberately untouched: these rings exist so a flood
//! of high-volume kinds (likes, joins) cannot evict rare evidence (gifts)
//! before anyone looks.
use super::{kind_ring_capacity, recover_mutex, DomainEvent, EventBus, KindRingEntry};
use serde_json::Value;
use std::sync::Arc;

/// One memory-resident history row. `cursor` is zero for events that were
/// recorded without feed publication (suppressed by decision rules).
#[derive(Debug, Clone)]
pub struct LiveHistoryMemoryEntry {
    pub cursor: u64,
    pub at: i64,
    pub creator: Option<String>,
    pub event: Value,
}

/// Shared memory/disk filter shape. `author` matches author or nickname,
/// case-insensitive substring; `text` matches the serialized payload, also
/// case-insensitive — deliberately simple so both stores agree exactly.
#[derive(Debug, Clone, Default)]
pub struct LiveHistoryFilter {
    pub creator: Option<String>,
    pub kinds: Vec<String>,
    pub author: Option<String>,
    pub text: Option<String>,
    pub since_ms: Option<i64>,
    pub until_ms: Option<i64>,
    pub limit: usize,
}

fn contains_ci(haystack: &str, needle: &str) -> bool {
    haystack.to_lowercase().contains(&needle.to_lowercase())
}

fn matches_payload(payload: &Value, filter: &LiveHistoryFilter, creator: Option<&str>) -> bool {
    if let Some(want) = &filter.creator {
        let have = creator
            .map(str::to_owned)
            .or_else(|| {
                payload
                    .get("creatorId")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .unwrap_or_default();
        if have != *want {
            return false;
        }
    }
    if let Some(needle) = &filter.author {
        let matches = ["author", "nickname"]
            .iter()
            .filter_map(|field| payload.get(*field).and_then(Value::as_str))
            .any(|value| contains_ci(value, needle));
        if !matches {
            return false;
        }
    }
    if let Some(needle) = &filter.text {
        let serialized = payload.to_string();
        if !contains_ci(&serialized, needle) {
            return false;
        }
    }
    true
}

fn kind_of(payload: &Value) -> String {
    payload
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

impl EventBus {
    /// Records one ui event into the per-kind memory rings. Called from the
    /// serialized publication path, so `cursor` ordering matches `at` ordering.
    /// Suppressed events pass cursor zero: they never entered the feed sequence.
    pub(crate) fn record_live_history_memory(
        &self,
        cursor: u64,
        at: i64,
        creator: Option<&str>,
        event: &Arc<DomainEvent>,
    ) {
        let DomainEvent::LiveUiEvent { event: payload } = event.as_ref() else {
            return;
        };
        let kind = kind_of(payload);
        if kind.is_empty() {
            return;
        }
        let mut history = recover_mutex(&self.feed_history, "live feed history");
        let ring = history.by_kind.entry(kind.clone()).or_default();
        ring.push_back(KindRingEntry {
            cursor,
            at,
            creator: creator
                .filter(|id| super::valid_creator_id(id))
                .map(str::to_owned),
            event: Arc::clone(event),
        });
        let capacity = kind_ring_capacity(&kind);
        while ring.len() > capacity {
            ring.pop_front();
        }
    }

    /// Records an event a decision rule kept out of the feed. It enters the
    /// investigation history (memory rings and the persisted writer) but never
    /// the feed journal, so recovery clients never render it.
    pub fn record_suppressed_live_event(&self, event: Value, creator: Option<&str>) {
        let at = crate::helpers::now_millis() as i64;
        let event = Arc::new(DomainEvent::LiveUiEvent { event });
        self.record_live_history_memory(0, at, creator, &event);
        #[cfg(feature = "persistence")]
        self.submit_live_history(&event, at, creator);
    }

    /// Best-effort submission to the persisted writer. Never blocks the
    /// publication path: a full channel drops the record and the writer
    /// counts the loss.
    #[cfg(feature = "persistence")]
    pub(crate) fn submit_live_history(
        &self,
        event: &Arc<DomainEvent>,
        at: i64,
        creator: Option<&str>,
    ) {
        let Some(writer) = self.live_history_writer() else {
            return;
        };
        let DomainEvent::LiveUiEvent { event: payload } = event.as_ref() else {
            return;
        };
        let kind = kind_of(payload);
        if kind.is_empty() {
            return;
        }
        let record = crate::db::history::HistoryEventRecord {
            correlation_id: payload
                .get("correlationId")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| format!("nocorrelation-{at}-{}", fastrand::u64(..))),
            creator: creator
                .filter(|id| super::valid_creator_id(id))
                .map(str::to_owned)
                .or_else(|| {
                    payload
                        .get("creatorId")
                        .and_then(Value::as_str)
                        .filter(|id| super::valid_creator_id(id))
                        .map(str::to_owned)
                })
                .unwrap_or_default(),
            room_id: payload
                .get("roomId")
                .and_then(Value::as_str)
                .map(str::to_owned),
            at,
            kind,
            author: payload
                .get("author")
                .and_then(Value::as_str)
                .map(str::to_owned),
            nickname: payload
                .get("nickname")
                .and_then(Value::as_str)
                .map(str::to_owned),
            suppressed: payload
                .get("suppressed")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            payload: payload.to_string(),
        };
        let _ = writer.try_submit(record);
    }

    /// Newest-first memory scan over the per-kind rings. Scanning is bounded
    /// by the ring capacities (a few thousand entries worst case), so no
    /// indexing is needed beyond the per-kind partition.
    pub fn live_history_memory(&self, filter: &LiveHistoryFilter) -> Vec<LiveHistoryMemoryEntry> {
        let history = recover_mutex(&self.feed_history, "live feed history");
        let mut matches = Vec::new();
        let rings: Vec<&std::collections::VecDeque<KindRingEntry>> = if filter.kinds.is_empty() {
            history.by_kind.values().collect()
        } else {
            filter
                .kinds
                .iter()
                .filter_map(|kind| history.by_kind.get(kind))
                .collect()
        };
        for ring in rings {
            for entry in ring.iter().rev() {
                if filter.since_ms.is_some_and(|since| entry.at < since) {
                    // Rings are capture-ordered: everything deeper is older.
                    break;
                }
                if filter.until_ms.is_some_and(|until| entry.at > until) {
                    continue;
                }
                let DomainEvent::LiveUiEvent { event: payload } = entry.event.as_ref() else {
                    continue;
                };
                if !matches_payload(payload, filter, entry.creator.as_deref()) {
                    continue;
                }
                matches.push(LiveHistoryMemoryEntry {
                    cursor: entry.cursor,
                    at: entry.at,
                    creator: entry.creator.clone(),
                    event: payload.clone(),
                });
            }
        }
        matches.sort_by(|a, b| b.at.cmp(&a.at).then(b.cursor.cmp(&a.cursor)));
        matches.truncate(filter.limit.clamp(1, 500));
        matches
    }

    /// Per-kind ring depth, for coverage reporting.
    pub fn live_history_memory_stats(&self) -> (usize, Vec<(String, usize)>) {
        let history = recover_mutex(&self.feed_history, "live feed history");
        let mut total = 0usize;
        let mut per_kind: Vec<(String, usize)> = history
            .by_kind
            .iter()
            .map(|(kind, ring)| {
                total += ring.len();
                (kind.clone(), ring.len())
            })
            .collect();
        per_kind.sort_by_key(|entry| std::cmp::Reverse(entry.1));
        (total, per_kind)
    }

    /// Memory coverage watermark: oldest and newest capture times still
    /// resident. Empty rings report `None`.
    pub fn live_history_memory_span(&self) -> (Option<i64>, Option<i64>) {
        let history = recover_mutex(&self.feed_history, "live feed history");
        let mut oldest: Option<i64> = None;
        let mut newest: Option<i64> = None;
        for ring in history.by_kind.values() {
            if let Some(front) = ring.front() {
                oldest = Some(oldest.map_or(front.at, |at| at.min(front.at)));
            }
            if let Some(back) = ring.back() {
                newest = Some(newest.map_or(back.at, |at| at.max(back.at)));
            }
        }
        (oldest, newest)
    }
}
