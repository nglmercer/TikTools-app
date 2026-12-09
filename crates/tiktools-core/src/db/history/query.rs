//! Read queries for the live event history.
//!
//! All filters are built as numbered `?NNN` placeholders bound through
//! `params_from_iter`, so user input is never interpolated into the SQL
//! text. Substring filters escape `\`, `%`, and `_` and rely on
//! SQLite's ASCII case-insensitive `LIKE` with `ESCAPE '\'`.

use rusqlite::types::Value;

use super::{HistoryQuery, HistoryRow, HistoryStats};

/// Turns a user substring into a `LIKE` pattern matching it literally,
/// case-insensitively (SQLite `LIKE` folds ASCII case), anywhere in
/// the target text. Backslash is escaped first so the escapes added
/// for `%` and `_` are not themselves re-escaped.
fn like_pattern(value: &str) -> String {
    let escaped = value
        .replace('\\', r"\\")
        .replace('%', r"\%")
        .replace('_', r"\_");
    format!("%{escaped}%")
}

/// Newest-first history rows matching `q` (`at DESC, id DESC`).
///
/// `limit` is clamped to `1..=500`. The `author` filter matches either
/// `author` or `nickname`; the `text` filter matches `payload`. An
/// empty substring imposes no constraint. `since_ms`/`until_ms` are
/// inclusive bounds on `at`.
pub fn query_history(
    conn: &rusqlite::Connection,
    q: &HistoryQuery,
) -> Result<Vec<HistoryRow>, rusqlite::Error> {
    let mut sql = String::from(
        "SELECT id, correlation_id, creator_unique_id, room_id, at, kind,
                author, nickname, suppressed, payload
         FROM live_event_history",
    );
    let mut conditions: Vec<String> = Vec::new();
    let mut values: Vec<Value> = Vec::new();

    if let Some(creator) = &q.creator {
        values.push(Value::Text(creator.clone()));
        conditions.push(format!("creator_unique_id = ?{}", values.len()));
    }
    if !q.kinds.is_empty() {
        let mut placeholders: Vec<String> = Vec::with_capacity(q.kinds.len());
        for kind in &q.kinds {
            values.push(Value::Text(kind.clone()));
            placeholders.push(format!("?{}", values.len()));
        }
        conditions.push(format!("kind IN ({})", placeholders.join(", ")));
    }
    if let Some(author) = &q.author {
        if !author.is_empty() {
            values.push(Value::Text(like_pattern(author)));
            let index = values.len();
            conditions.push(format!(
                "(author LIKE ?{index} ESCAPE '\\' \
                 OR nickname LIKE ?{index} ESCAPE '\\')"
            ));
        }
    }
    if let Some(text) = &q.text {
        if !text.is_empty() {
            values.push(Value::Text(like_pattern(text)));
            let index = values.len();
            conditions.push(format!("payload LIKE ?{index} ESCAPE '\\'"));
        }
    }
    if let Some(since_ms) = q.since_ms {
        values.push(Value::Integer(since_ms));
        conditions.push(format!("at >= ?{}", values.len()));
    }
    if let Some(until_ms) = q.until_ms {
        values.push(Value::Integer(until_ms));
        conditions.push(format!("at <= ?{}", values.len()));
    }

    if !conditions.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&conditions.join(" AND "));
    }
    values.push(Value::Integer(q.limit.clamp(1, 500) as i64));
    sql.push_str(&format!(
        " ORDER BY at DESC, id DESC LIMIT ?{}",
        values.len()
    ));

    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(rusqlite::params_from_iter(values.iter()), |row| {
        Ok(HistoryRow {
            id: row.get(0)?,
            correlation_id: row.get(1)?,
            creator: row.get(2)?,
            room_id: row.get(3)?,
            at: row.get(4)?,
            kind: row.get(5)?,
            author: row.get(6)?,
            nickname: row.get(7)?,
            suppressed: row.get::<_, i64>(8)? != 0,
            payload: row.get(9)?,
        })
    })?;
    rows.collect()
}

/// `(total_rows, oldest_at, newest_at, per_kind)` for the whole table.
///
/// `per_kind` is sorted by count descending, with `kind` ascending as
/// a deterministic tie-break. On an empty table the bounds are `None`
/// and `per_kind` is empty.
pub fn history_stats(conn: &rusqlite::Connection) -> Result<HistoryStats, rusqlite::Error> {
    let (total_rows, oldest_at, newest_at): (i64, Option<i64>, Option<i64>) = conn.query_row(
        "SELECT COUNT(*), MIN(at), MAX(at) FROM live_event_history",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    let mut statement = conn.prepare(
        "SELECT kind, COUNT(*) FROM live_event_history
         GROUP BY kind
         ORDER BY COUNT(*) DESC, kind ASC",
    )?;
    let per_kind = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(HistoryStats {
        total_rows,
        oldest_at,
        newest_at,
        per_kind,
    })
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use super::super::write::insert_batch;
    use super::super::{ensure_history_schema, HistoryEventRecord};
    use super::*;

    fn memory_connection() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        ensure_history_schema(&connection).unwrap();
        connection
    }

    fn record(
        correlation_id: &str,
        creator: &str,
        kind: &str,
        at: i64,
        author: Option<&str>,
        payload: &str,
    ) -> HistoryEventRecord {
        HistoryEventRecord {
            correlation_id: correlation_id.into(),
            creator: creator.into(),
            room_id: Some("room-1".into()),
            at,
            kind: kind.into(),
            author: author.map(Into::into),
            nickname: None,
            suppressed: false,
            payload: payload.into(),
        }
    }

    fn seed(connection: &mut Connection, records: &[HistoryEventRecord]) {
        let tx = connection.transaction().unwrap();
        insert_batch(&tx, records).unwrap();
        tx.commit().unwrap();
    }

    fn query(connection: &Connection, q: &HistoryQuery) -> Vec<HistoryRow> {
        query_history(connection, q).unwrap()
    }

    fn correlation_ids(rows: &[HistoryRow]) -> Vec<&str> {
        rows.iter().map(|row| row.correlation_id.as_str()).collect()
    }

    fn owned_correlation_ids(rows: &[HistoryRow]) -> Vec<String> {
        rows.iter().map(|row| row.correlation_id.clone()).collect()
    }

    fn base_query() -> HistoryQuery {
        HistoryQuery {
            limit: 500,
            ..Default::default()
        }
    }

    #[test]
    fn empty_table_returns_no_rows_and_empty_stats() {
        let connection = memory_connection();
        assert!(query(&connection, &base_query()).is_empty());
        assert_eq!(
            history_stats(&connection).unwrap(),
            HistoryStats {
                total_rows: 0,
                oldest_at: None,
                newest_at: None,
                per_kind: Vec::new(),
            }
        );
    }

    #[test]
    fn rows_are_newest_first_by_at_then_id() {
        let mut connection = memory_connection();
        seed(
            &mut connection,
            &[
                record("c-1", "creator-a", "chat", 300, None, "{}"),
                record("c-2", "creator-a", "chat", 100, None, "{}"),
                record("c-3", "creator-a", "chat", 200, None, "{}"),
                // Same `at` as c-1 but inserted later: larger id wins.
                record("c-4", "creator-a", "chat", 300, None, "{}"),
            ],
        );

        let rows = query(&connection, &base_query());
        assert_eq!(correlation_ids(&rows), ["c-4", "c-1", "c-3", "c-2"]);
    }

    #[test]
    fn stored_fields_round_trip_into_history_row() {
        let mut connection = memory_connection();
        let mut stored = record("c-1", "creator-a", "gift", 4242, Some("alice"), "{\"x\":1}");
        stored.room_id = Some("room-9".into());
        stored.nickname = Some("Alice A".into());
        stored.suppressed = true;
        seed(&mut connection, &[stored]);

        let rows = query(&connection, &base_query());
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert!(row.id > 0);
        assert_eq!(row.correlation_id, "c-1");
        assert_eq!(row.creator, "creator-a");
        assert_eq!(row.room_id.as_deref(), Some("room-9"));
        assert_eq!(row.at, 4242);
        assert_eq!(row.kind, "gift");
        assert_eq!(row.author.as_deref(), Some("alice"));
        assert_eq!(row.nickname.as_deref(), Some("Alice A"));
        assert!(row.suppressed);
        assert_eq!(row.payload, "{\"x\":1}");
    }

    #[test]
    fn creator_filter_is_exact() {
        let mut connection = memory_connection();
        seed(
            &mut connection,
            &[
                record("c-1", "creator-a", "chat", 100, None, "{}"),
                record("c-2", "creator-a-extra", "chat", 200, None, "{}"),
                record("c-3", "creator-b", "chat", 300, None, "{}"),
            ],
        );

        let q = HistoryQuery {
            creator: Some("creator-a".into()),
            ..base_query()
        };
        // Exact match: "creator-a-extra" must not leak in.
        assert_eq!(correlation_ids(&query(&connection, &q)), ["c-1"]);
    }

    #[test]
    fn kinds_filter_matches_any_listed_kind() {
        let mut connection = memory_connection();
        seed(
            &mut connection,
            &[
                record("c-1", "creator-a", "chat", 100, None, "{}"),
                record("c-2", "creator-a", "gift", 200, None, "{}"),
                record("c-3", "creator-a", "like", 300, None, "{}"),
                record("c-4", "creator-a", "member", 400, None, "{}"),
            ],
        );

        let q = HistoryQuery {
            kinds: vec!["gift".into(), "like".into()],
            ..base_query()
        };
        assert_eq!(correlation_ids(&query(&connection, &q)), ["c-3", "c-2"]);

        // Empty kind list means all kinds.
        assert_eq!(query(&connection, &base_query()).len(), 4);
    }

    #[test]
    fn author_filter_is_case_insensitive_over_author_or_nickname() {
        let mut connection = memory_connection();
        let mut nicknamed = record("c-2", "creator-a", "chat", 200, None, "{}");
        nicknamed.nickname = Some("Bobby Tables".into());
        seed(
            &mut connection,
            &[
                record("c-1", "creator-a", "chat", 100, Some("Alice"), "{}"),
                nicknamed,
                record("c-3", "creator-a", "chat", 300, Some("Carol"), "{}"),
            ],
        );

        let by_author = HistoryQuery {
            author: Some("alice".into()),
            ..base_query()
        };
        assert_eq!(correlation_ids(&query(&connection, &by_author)), ["c-1"]);

        let by_nickname = HistoryQuery {
            author: Some("BOB".into()),
            ..base_query()
        };
        assert_eq!(correlation_ids(&query(&connection, &by_nickname)), ["c-2"]);

        let by_nickname_fragment = HistoryQuery {
            author: Some("tables".into()),
            ..base_query()
        };
        assert_eq!(
            correlation_ids(&query(&connection, &by_nickname_fragment)),
            ["c-2"]
        );
    }

    #[test]
    fn author_filter_escapes_like_wildcards() {
        let mut connection = memory_connection();
        seed(
            &mut connection,
            &[
                record(
                    "percent",
                    "creator-a",
                    "chat",
                    100,
                    Some("100% legit"),
                    "{}",
                ),
                record(
                    "thousand",
                    "creator-a",
                    "chat",
                    200,
                    Some("1000 legit"),
                    "{}",
                ),
                record("under", "creator-a", "chat", 300, Some("a_b"), "{}"),
                record("axb", "creator-a", "chat", 400, Some("axb"), "{}"),
                record("backslash", "creator-a", "chat", 500, Some(r"a\b"), "{}"),
                record("plain", "creator-a", "chat", 600, Some("ab"), "{}"),
            ],
        );

        let search = |author: &str| {
            let q = HistoryQuery {
                author: Some(author.into()),
                ..base_query()
            };
            owned_correlation_ids(&query(&connection, &q))
        };
        // Unescaped, "%" would match every author; escaped it is literal.
        assert_eq!(search("%"), ["percent"]);
        // Unescaped, "_" would match the "x" in "axb".
        assert_eq!(search("a_b"), ["under"]);
        assert_eq!(search("A_B"), ["under"]);
        // Backslash in the input matches a literal backslash only.
        assert_eq!(search(r"a\b"), ["backslash"]);
        assert_eq!(search("100%"), ["percent"]);
    }

    #[test]
    fn text_filter_is_case_insensitive_over_payload_and_escaped() {
        let mut connection = memory_connection();
        seed(
            &mut connection,
            &[
                record(
                    "c-1",
                    "creator-a",
                    "chat",
                    100,
                    None,
                    "{\"text\":\"Hello %World_\"}",
                ),
                record(
                    "c-2",
                    "creator-a",
                    "chat",
                    200,
                    None,
                    "{\"text\":\"hello world!\"}",
                ),
                record("c-3", "creator-a", "gift", 300, None, "{\"text\":\"bye\"}"),
            ],
        );

        let search = |text: &str| {
            let q = HistoryQuery {
                text: Some(text.into()),
                ..base_query()
            };
            owned_correlation_ids(&query(&connection, &q))
        };
        assert_eq!(search("HELLO"), ["c-2", "c-1"]);
        // Literal "%W" occurs only in c-1; unescaped it would also
        // match " world" in c-2.
        assert_eq!(search("%world_"), ["c-1"]);
        assert_eq!(search("%"), ["c-1"]);
        assert_eq!(search("_"), ["c-1"]);
        assert!(search("missing").is_empty());
    }

    #[test]
    fn time_bounds_are_inclusive() {
        let mut connection = memory_connection();
        seed(
            &mut connection,
            &[
                record("c-1", "creator-a", "chat", 100, None, "{}"),
                record("c-2", "creator-a", "chat", 200, None, "{}"),
                record("c-3", "creator-a", "chat", 300, None, "{}"),
            ],
        );

        let window = HistoryQuery {
            since_ms: Some(200),
            until_ms: Some(300),
            ..base_query()
        };
        assert_eq!(
            correlation_ids(&query(&connection, &window)),
            ["c-3", "c-2"]
        );

        let since_only = HistoryQuery {
            since_ms: Some(300),
            ..base_query()
        };
        assert_eq!(correlation_ids(&query(&connection, &since_only)), ["c-3"]);

        let until_only = HistoryQuery {
            until_ms: Some(100),
            ..base_query()
        };
        assert_eq!(correlation_ids(&query(&connection, &until_only)), ["c-1"]);
    }

    #[test]
    fn filters_combine_conjunctively() {
        let mut connection = memory_connection();
        seed(
            &mut connection,
            &[
                record(
                    "match",
                    "creator-a",
                    "gift",
                    200,
                    Some("Alice"),
                    "{\"coin\":1}",
                ),
                record(
                    "wrong-kind",
                    "creator-a",
                    "chat",
                    200,
                    Some("Alice"),
                    "{\"coin\":1}",
                ),
                record(
                    "wrong-author",
                    "creator-a",
                    "gift",
                    200,
                    Some("Bob"),
                    "{\"coin\":1}",
                ),
                record(
                    "wrong-time",
                    "creator-a",
                    "gift",
                    999,
                    Some("Alice"),
                    "{\"coin\":1}",
                ),
                record(
                    "wrong-text",
                    "creator-a",
                    "gift",
                    200,
                    Some("Alice"),
                    "{\"gem\":1}",
                ),
                record(
                    "wrong-creator",
                    "creator-b",
                    "gift",
                    200,
                    Some("Alice"),
                    "{\"coin\":1}",
                ),
            ],
        );

        let q = HistoryQuery {
            creator: Some("creator-a".into()),
            kinds: vec!["gift".into()],
            author: Some("ali".into()),
            text: Some("COIN".into()),
            since_ms: Some(100),
            until_ms: Some(300),
            ..base_query()
        };
        assert_eq!(correlation_ids(&query(&connection, &q)), ["match"]);
    }

    #[test]
    fn limit_is_clamped_to_one_through_five_hundred() {
        let mut connection = memory_connection();
        let records: Vec<HistoryEventRecord> = (0..505)
            .map(|n| record(&format!("c-{n}"), "creator-a", "chat", 1000 + n, None, "{}"))
            .collect();
        seed(&mut connection, &records);

        // Limit 0 clamps up to 1 (the newest row).
        let zero = HistoryQuery {
            limit: 0,
            ..Default::default()
        };
        let rows = query(&connection, &zero);
        assert_eq!(correlation_ids(&rows), ["c-504"]);

        let two = HistoryQuery {
            limit: 2,
            ..Default::default()
        };
        assert_eq!(
            correlation_ids(&query(&connection, &two)),
            ["c-504", "c-503"]
        );

        // Limit above 500 clamps down to 500.
        let huge = HistoryQuery {
            limit: 10_000,
            ..Default::default()
        };
        let rows = query(&connection, &huge);
        assert_eq!(rows.len(), 500);
        assert_eq!(rows[0].correlation_id, "c-504");
        assert_eq!(rows[499].correlation_id, "c-5");
    }

    #[test]
    fn stats_report_totals_bounds_and_per_kind_counts() {
        let mut connection = memory_connection();
        seed(
            &mut connection,
            &[
                record("c-1", "creator-a", "gift", 100, None, "{}"),
                record("c-2", "creator-b", "gift", 900, None, "{}"),
                record("c-3", "creator-a", "chat", 300, None, "{}"),
                record("c-4", "creator-a", "chat", 200, None, "{}"),
                record("c-5", "creator-a", "like", 500, None, "{}"),
            ],
        );

        let stats = history_stats(&connection).unwrap();
        assert_eq!(stats.total_rows, 5);
        assert_eq!(stats.oldest_at, Some(100));
        assert_eq!(stats.newest_at, Some(900));
        let per_kind = stats.per_kind;
        // Count descending; chat/gift tie broken by kind ascending.
        assert_eq!(
            per_kind,
            vec![
                ("chat".to_string(), 2),
                ("gift".to_string(), 2),
                ("like".to_string(), 1),
            ]
        );
    }

    #[test]
    fn empty_substring_filters_impose_no_constraint() {
        let mut connection = memory_connection();
        seed(
            &mut connection,
            &[
                record("c-1", "creator-a", "chat", 100, None, "{\"a\":1}"),
                record("c-2", "creator-a", "chat", 200, Some("Bob"), "{\"b\":2}"),
            ],
        );

        let q = HistoryQuery {
            author: Some(String::new()),
            text: Some(String::new()),
            ..base_query()
        };
        assert_eq!(query(&connection, &q).len(), 2);
    }
}
