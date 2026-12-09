//! Bulk inserts and retention enforcement for the live event history.
//!
//! Both helpers run inside a caller-owned transaction so a batch and
//! its retention pass commit or roll back together.

use rusqlite::params;
use std::collections::BTreeSet;

use super::{kind_retention_cap, HistoryEventRecord, GLOBAL_ROW_CAP};

/// Inserts `records`, ignoring any whose `correlation_id` is already
/// stored (including duplicates within `records` itself).
///
/// Returns the number of rows actually inserted, which is therefore
/// the count of new, non-duplicate records. The first copy wins:
/// replays never overwrite the stored payload.
pub(crate) fn insert_batch(
    tx: &rusqlite::Transaction,
    records: &[HistoryEventRecord],
) -> Result<usize, rusqlite::Error> {
    if records.is_empty() {
        return Ok(0);
    }
    let mut statement = tx.prepare(
        "INSERT OR IGNORE INTO live_event_history (
             correlation_id, creator_unique_id, room_id, at, kind,
             author, nickname, suppressed, payload
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
    )?;
    let mut inserted = 0usize;
    for record in records {
        inserted += statement.execute(params![
            record.correlation_id,
            record.creator,
            record.room_id,
            record.at,
            record.kind,
            record.author,
            record.nickname,
            i64::from(record.suppressed),
            record.payload,
        ])?;
    }
    Ok(inserted)
}

/// Evicts the oldest rows beyond the retention caps.
///
/// For each distinct `(creator, kind)` pair in `touched`, all but the
/// newest [`kind_retention_cap`] rows for that pair are deleted in a
/// single `DELETE` whose `NOT IN` subquery keeps the newest ids.
/// Pairs absent from `touched` are left alone (the caller passes only
/// pairs present in the just-committed batch). Afterwards the same
/// single-delete shape enforces [`GLOBAL_ROW_CAP`] table-wide.
///
/// Returns the total number of rows deleted across both passes.
pub(crate) fn enforce_retention(
    tx: &rusqlite::Transaction,
    touched: &[(String, String)],
) -> Result<u64, rusqlite::Error> {
    let distinct: BTreeSet<&(String, String)> = touched.iter().collect();
    let mut deleted: u64 = 0;
    for (creator, kind) in distinct {
        let cap = kind_retention_cap(kind);
        deleted += tx.execute(
            "DELETE FROM live_event_history
             WHERE creator_unique_id = ?1 AND kind = ?2
               AND id NOT IN (
                   SELECT id FROM live_event_history
                   WHERE creator_unique_id = ?1 AND kind = ?2
                   ORDER BY id DESC
                   LIMIT ?3
               )",
            params![creator, kind, cap],
        )? as u64;
    }
    deleted += tx.execute(
        "DELETE FROM live_event_history
         WHERE id NOT IN (
             SELECT id FROM live_event_history
             ORDER BY id DESC
             LIMIT ?1
         )",
        params![GLOBAL_ROW_CAP],
    )? as u64;
    Ok(deleted)
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use super::super::ensure_history_schema;
    use super::*;

    fn memory_connection() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        ensure_history_schema(&connection).unwrap();
        connection
    }

    fn record(correlation_id: &str, creator: &str, kind: &str, at: i64) -> HistoryEventRecord {
        HistoryEventRecord {
            correlation_id: correlation_id.into(),
            creator: creator.into(),
            room_id: Some("room-1".into()),
            at,
            kind: kind.into(),
            author: Some("author".into()),
            nickname: Some("Author".into()),
            suppressed: false,
            payload: "{}".into(),
        }
    }

    fn insert(connection: &mut Connection, records: &[HistoryEventRecord]) -> usize {
        let tx = connection.transaction().unwrap();
        let inserted = insert_batch(&tx, records).unwrap();
        tx.commit().unwrap();
        inserted
    }

    fn enforce(connection: &mut Connection, touched: &[(String, String)]) -> u64 {
        let tx = connection.transaction().unwrap();
        let deleted = enforce_retention(&tx, touched).unwrap();
        tx.commit().unwrap();
        deleted
    }

    fn row_count(connection: &Connection) -> i64 {
        connection
            .query_row("SELECT COUNT(*) FROM live_event_history", [], |row| {
                row.get(0)
            })
            .unwrap()
    }

    fn pair_count(connection: &Connection, creator: &str, kind: &str) -> i64 {
        connection
            .query_row(
                "SELECT COUNT(*) FROM live_event_history
                 WHERE creator_unique_id = ?1 AND kind = ?2",
                params![creator, kind],
                |row| row.get(0),
            )
            .unwrap()
    }

    fn correlation_exists(connection: &Connection, correlation_id: &str) -> bool {
        connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM live_event_history WHERE correlation_id = ?1)",
                params![correlation_id],
                |row| row.get(0),
            )
            .unwrap()
    }

    /// Bulk-inserts `count` rows for one pair via a recursive CTE, so
    /// cap tests stay fast without looping through `insert_batch`.
    /// Correlation ids are `<prefix>-<kind>-<n>` with `n` starting at 1.
    fn bulk_insert(
        connection: &Connection,
        prefix: &str,
        creator: &str,
        kind: &str,
        count: i64,
        base_at: i64,
    ) {
        connection
            .execute(
                "WITH RECURSIVE seq(n) AS (
                     SELECT 1
                     UNION ALL
                     SELECT n + 1 FROM seq WHERE n < ?4
                 )
                 INSERT INTO live_event_history (
                     correlation_id, creator_unique_id, room_id, at, kind,
                     author, nickname, suppressed, payload
                 )
                 SELECT printf('%s-%s-%d', ?1, ?2, n), ?3, NULL, ?5 + n,
                        ?2, NULL, NULL, 0, '{}'
                 FROM seq",
                params![prefix, kind, creator, count, base_at],
            )
            .unwrap();
    }

    fn touched(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(creator, kind)| ((*creator).into(), (*kind).into()))
            .collect()
    }

    #[test]
    fn kind_caps_match_specification() {
        assert_eq!(kind_retention_cap("gift"), 5000);
        assert_eq!(kind_retention_cap("chat"), 20000);
        assert_eq!(kind_retention_cap("like"), 5000);
        assert_eq!(kind_retention_cap("member"), 10000);
        assert_eq!(kind_retention_cap("social"), 5000);
        // Unknown kinds fall back to the conservative default.
        assert_eq!(kind_retention_cap("something-new"), 5000);
        assert_eq!(kind_retention_cap(""), 5000);
        assert_eq!(GLOBAL_ROW_CAP, 200_000);
    }

    #[test]
    fn insert_batch_counts_only_new_rows() {
        let mut connection = memory_connection();
        let records = vec![
            record("c-1", "creator-a", "chat", 100),
            record("c-2", "creator-a", "gift", 200),
            record("c-3", "creator-b", "chat", 300),
        ];
        assert_eq!(insert(&mut connection, &records), 3);
        assert_eq!(row_count(&connection), 3);
        // An empty batch is a no-op, not an error.
        assert_eq!(insert(&mut connection, &[]), 0);
        assert_eq!(row_count(&connection), 3);
    }

    #[test]
    fn insert_batch_deduplicates_by_correlation_id() {
        let mut connection = memory_connection();
        let mut first = record("dup", "creator-a", "chat", 100);
        first.payload = "{\"v\":1}".into();
        assert_eq!(insert(&mut connection, &[first]), 1);

        let mut replay = record("dup", "creator-a", "chat", 100);
        replay.payload = "{\"v\":2}".into();
        assert_eq!(insert(&mut connection, &[replay]), 0);
        assert_eq!(row_count(&connection), 1);

        // The first copy wins; the replay must not overwrite it.
        let payload: String = connection
            .query_row(
                "SELECT payload FROM live_event_history WHERE correlation_id = 'dup'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(payload, "{\"v\":1}");
    }

    #[test]
    fn insert_batch_deduplicates_within_one_batch() {
        let mut connection = memory_connection();
        let records = vec![
            record("c-1", "creator-a", "chat", 100),
            record("c-1", "creator-a", "chat", 100),
            record("c-2", "creator-a", "chat", 101),
        ];
        assert_eq!(insert(&mut connection, &records), 2);
        assert_eq!(row_count(&connection), 2);
    }

    #[test]
    fn fields_round_trip_through_storage() {
        let mut connection = memory_connection();
        let mut stored = record("c-1", "creator-a", "gift", 1234);
        stored.room_id = None;
        stored.author = None;
        stored.nickname = None;
        stored.suppressed = true;
        assert_eq!(insert(&mut connection, &[stored]), 1);

        let row = connection
            .query_row(
                "SELECT creator_unique_id, room_id, at, kind, author,
                        nickname, suppressed, payload
                 FROM live_event_history WHERE correlation_id = 'c-1'",
                [],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, Option<String>>(1)?,
                        row.get::<_, i64>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, Option<String>>(4)?,
                        row.get::<_, Option<String>>(5)?,
                        row.get::<_, i64>(6)?,
                        row.get::<_, String>(7)?,
                    ))
                },
            )
            .unwrap();
        assert_eq!(
            row,
            (
                "creator-a".to_string(),
                None,
                1234,
                "gift".to_string(),
                None,
                None,
                1,
                "{}".to_string(),
            )
        );
    }

    #[test]
    fn retention_evicts_oldest_beyond_gift_cap() {
        let mut connection = memory_connection();
        bulk_insert(&connection, "g", "creator-a", "gift", 5003, 1000);
        assert_eq!(row_count(&connection), 5003);

        let deleted = enforce(&mut connection, &touched(&[("creator-a", "gift")]));
        assert_eq!(deleted, 3);
        assert_eq!(pair_count(&connection, "creator-a", "gift"), 5000);
        // Oldest evicted, newest retained.
        assert!(!correlation_exists(&connection, "g-gift-1"));
        assert!(!correlation_exists(&connection, "g-gift-3"));
        assert!(correlation_exists(&connection, "g-gift-4"));
        assert!(correlation_exists(&connection, "g-gift-5003"));

        // Idempotent: a second pass deletes nothing.
        assert_eq!(
            enforce(&mut connection, &touched(&[("creator-a", "gift")])),
            0
        );
    }

    #[test]
    fn retention_uses_larger_chat_cap() {
        let mut connection = memory_connection();
        bulk_insert(&connection, "c", "creator-a", "chat", 20002, 1000);

        let deleted = enforce(&mut connection, &touched(&[("creator-a", "chat")]));
        assert_eq!(deleted, 2);
        assert_eq!(pair_count(&connection, "creator-a", "chat"), 20000);
        assert!(!correlation_exists(&connection, "c-chat-2"));
        assert!(correlation_exists(&connection, "c-chat-20002"));
    }

    #[test]
    fn retention_is_scoped_to_the_touched_pair() {
        let mut connection = memory_connection();
        bulk_insert(&connection, "ga", "creator-a", "gift", 5002, 1000);
        bulk_insert(&connection, "gb", "creator-b", "gift", 3, 1000);
        bulk_insert(&connection, "ca", "creator-a", "chat", 4, 1000);

        let deleted = enforce(&mut connection, &touched(&[("creator-a", "gift")]));
        assert_eq!(deleted, 2);
        assert_eq!(pair_count(&connection, "creator-a", "gift"), 5000);
        // Other creators and other kinds of the same creator untouched.
        assert_eq!(pair_count(&connection, "creator-b", "gift"), 3);
        assert_eq!(pair_count(&connection, "creator-a", "chat"), 4);
    }

    #[test]
    fn retention_leaves_untouched_pairs_over_cap_until_touched() {
        let mut connection = memory_connection();
        bulk_insert(&connection, "g", "creator-a", "gift", 5002, 1000);

        // Touching a different kind of the same creator must not evict gift.
        let deleted = enforce(&mut connection, &touched(&[("creator-a", "chat")]));
        assert_eq!(deleted, 0);
        assert_eq!(pair_count(&connection, "creator-a", "gift"), 5002);
    }

    #[test]
    fn retention_is_a_noop_under_cap() {
        let mut connection = memory_connection();
        let records = vec![
            record("c-1", "creator-a", "chat", 100),
            record("c-2", "creator-a", "chat", 101),
        ];
        insert(&mut connection, &records);

        assert_eq!(
            enforce(&mut connection, &touched(&[("creator-a", "chat")])),
            0
        );
        assert_eq!(row_count(&connection), 2);
        // Empty touched list on a small table deletes nothing.
        assert_eq!(enforce(&mut connection, &[]), 0);
    }

    #[test]
    fn retention_deduplicates_touched_pairs() {
        let mut connection = memory_connection();
        bulk_insert(&connection, "g", "creator-a", "gift", 5001, 1000);

        let deleted = enforce(
            &mut connection,
            &touched(&[("creator-a", "gift"), ("creator-a", "gift")]),
        );
        assert_eq!(deleted, 1);
        assert_eq!(pair_count(&connection, "creator-a", "gift"), 5000);
    }

    #[test]
    fn global_cap_evicts_oldest_across_the_table() {
        let mut connection = memory_connection();
        // Empty `touched` isolates the global pass from per-kind passes.
        bulk_insert(&connection, "all", "creator-a", "chat", 200_001, 1000);
        assert_eq!(row_count(&connection), 200_001);

        let deleted = enforce(&mut connection, &[]);
        assert_eq!(deleted, 1);
        assert_eq!(row_count(&connection), GLOBAL_ROW_CAP);
        assert!(!correlation_exists(&connection, "all-chat-1"));
        assert!(correlation_exists(&connection, "all-chat-200001"));
    }
}
