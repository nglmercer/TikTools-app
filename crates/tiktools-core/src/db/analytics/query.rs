use rusqlite::{params, Connection};

use super::super::sqlite::DatabaseError;
use super::super::DatabaseManager;
use super::aggregate::add_hour_totals;
use super::{
    AnalyticsAudience, AnalyticsDayRow, AnalyticsHourRow, AnalyticsSessionRow,
    AnalyticsSummaryData, AnalyticsTopViewer, AnalyticsTotals,
};

impl DatabaseManager {
    /// Range summary: totals, per-day series, top viewers, session count.
    ///
    /// `start_day`/`end_day` are day numbers in the caller's frame: UTC days
    /// when `tz_offset_secs` is 0, system-local days otherwise, where a local
    /// day holds the instants `t` with `(t + offset) / 86400 == day`. A UTC
    /// day row cannot be split across local days, so local-frame totals and
    /// day rows are aggregated from `analytics_hourly` whenever it holds rows
    /// for the window; without hourly rows (streams recorded before the
    /// hourly table existed) the summary falls back to the closest UTC days
    /// and leaves `hours` empty. `offset == 0` reproduces the legacy UTC
    /// behavior exactly.
    pub(crate) fn analytics_summary(
        &self,
        creator_unique_id: &str,
        start_day: i64,
        end_day: i64,
        top_limit: i64,
        tz_offset_secs: i64,
    ) -> Result<AnalyticsSummaryData, DatabaseError> {
        let offset = tz_offset_secs.clamp(-86_400, 86_400);
        let connection = self.open(&self.analytics_path())?;

        // UTC day window overlapped by the requested frame span. Viewer rows
        // cannot be split by hour, so top viewers always cover this window
        // (identical to [start_day, end_day] when offset == 0).
        let window_lo = (start_day * 86_400 - offset).div_euclid(86_400);
        let window_hi = ((end_day + 1) * 86_400 - 1 - offset).div_euclid(86_400);

        // UTC hour window covering the frame span.
        let hour_lo = (start_day * 86_400 - offset).div_euclid(3_600);
        // Exclusive upper bound, rounded up.
        let hour_hi_excl = ((end_day + 1) * 86_400 - offset + 3_599).div_euclid(3_600);

        let samples = hourly_samples(&connection, creator_unique_id, hour_lo, hour_hi_excl)?;

        // Local-frame aggregation from hourly rows (exact once data flows).
        // The gate is creator-wide, not window-wide: with any hourly rows on
        // record, zeros inside the window are real zeros; without hourly rows
        // the stream predates the hourly table and UTC fallback applies.
        let has_hourly: bool = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM analytics_hourly WHERE creator_unique_id = ?1)",
            params![creator_unique_id],
            |row| row.get(0),
        )?;
        let mut totals: Option<AnalyticsTotals> = None;
        let mut days: Option<Vec<AnalyticsDayRow>> = None;
        let mut hours: Vec<AnalyticsHourRow> = Vec::new();
        if offset != 0 && has_hourly {
            let local = local_frame_aggregate(&samples, start_day, end_day, offset);
            hours = local.hours;
            totals = Some(local.totals);
            days = Some(local.days);
        }

        // UTC day bounds for the legacy daily-table path: the requested span
        // itself when offset == 0, else the closest UTC days (local noon) so
        // pre-hourly data still resolves to a single sensible day per request.
        let (query_lo, query_hi) = if offset == 0 {
            (start_day, end_day)
        } else {
            (
                (start_day * 86_400 + 43_200 - offset).div_euclid(86_400),
                (end_day * 86_400 + 43_200 - offset).div_euclid(86_400),
            )
        };
        let totals = match totals {
            Some(totals) => totals,
            None => daily_totals(&connection, creator_unique_id, query_lo, query_hi)?,
        };
        let days = match days {
            Some(days) => days,
            None => daily_rows(&connection, creator_unique_id, query_lo, query_hi)?,
        };
        let limit = top_limit.clamp(1, 100);
        let mut top_viewers =
            top_viewers(&connection, creator_unique_id, window_lo, window_hi, limit)?;
        self.attach_viewer_avatars(&mut top_viewers);

        let audience = audience(&connection, creator_unique_id, window_lo, window_hi)?;
        // Session instants are exact, so the frame shift applies cleanly here
        // (identical to the legacy expression when offset == 0).
        let sessions: i64 = connection.query_row(
            "SELECT COUNT(*) FROM live_sessions
             WHERE creator_unique_id = ?1
               AND CAST((started_at + ?2) / 86400 AS INTEGER) BETWEEN ?3 AND ?4",
            params![creator_unique_id, offset, start_day, end_day],
            |row| row.get(0),
        )?;
        let session_list = session_rows(
            &connection,
            creator_unique_id,
            offset,
            start_day,
            end_day,
            &samples,
        )?;

        // Hour-of-day totals across the span, exact for single days and the
        // audience-pattern aggregate for longer ranges.
        if offset == 0 && !samples.is_empty() {
            hours.extend(utc_hour_pattern(&samples));
        }

        Ok(AnalyticsSummaryData {
            creator_unique_id: creator_unique_id.to_owned(),
            start_day,
            end_day,
            totals,
            days,
            top_viewers,
            sessions,
            hours,
            session_list,
            audience,
        })
    }

    /// Fills display-only avatars from the points `viewers` table. Best
    /// effort: a missing points database (or table) leaves every avatar
    /// as `None` instead of failing the summary.
    fn attach_viewer_avatars(&self, top_viewers: &mut [AnalyticsTopViewer]) {
        if top_viewers.is_empty() {
            return;
        }
        let connection = match self.open(&self.points_path()) {
            Ok(connection) => connection,
            Err(_) => return,
        };
        let mut statement = match connection.prepare("SELECT unique_id, avatar_url FROM viewers") {
            Ok(statement) => statement,
            Err(_) => return,
        };
        let rows = match statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
        }) {
            Ok(rows) => rows,
            Err(_) => return,
        };
        let mut by_unique_id = std::collections::HashMap::new();
        for (unique_id, avatar_url) in rows.flatten() {
            if let Some(url) = avatar_url.filter(|url| !url.is_empty()) {
                by_unique_id.insert(unique_id, url);
            }
        }
        for viewer in top_viewers.iter_mut() {
            viewer.avatar_url = by_unique_id.get(&viewer.unique_id).cloned();
        }
    }
}

/// Hourly counters of the UTC hours `[hour_lo, hour_hi_excl)`, oldest first.
fn hourly_samples(
    connection: &Connection,
    creator_unique_id: &str,
    hour_lo: i64,
    hour_hi_excl: i64,
) -> Result<Vec<(i64, AnalyticsTotals)>, DatabaseError> {
    let mut hourly_statement = connection.prepare(
        "SELECT hour, chats, gift_events, gifts, diamonds, like_events, likes,
                joins, follows, shares, peak_viewers
         FROM analytics_hourly
         WHERE creator_unique_id = ?1 AND hour >= ?2 AND hour < ?3
         ORDER BY hour ASC",
    )?;
    let samples = hourly_statement
        .query_map(params![creator_unique_id, hour_lo, hour_hi_excl], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                AnalyticsTotals {
                    chats: row.get(1)?,
                    gift_events: row.get(2)?,
                    gifts: row.get(3)?,
                    diamonds: row.get(4)?,
                    like_events: row.get(5)?,
                    likes: row.get(6)?,
                    joins: row.get(7)?,
                    follows: row.get(8)?,
                    shares: row.get(9)?,
                    peak_viewers: row.get(10)?,
                },
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(samples)
}

/// Totals, day rows and the hour-of-day pattern rebuilt from hourly samples
/// in a non-UTC frame.
struct LocalFrame {
    totals: AnalyticsTotals,
    days: Vec<AnalyticsDayRow>,
    hours: Vec<AnalyticsHourRow>,
}

fn local_frame_aggregate(
    samples: &[(i64, AnalyticsTotals)],
    start_day: i64,
    end_day: i64,
    offset: i64,
) -> LocalFrame {
    use std::collections::BTreeMap;
    let mut by_day: BTreeMap<i64, AnalyticsTotals> = BTreeMap::new();
    let mut by_hour: BTreeMap<i64, AnalyticsTotals> = BTreeMap::new();
    for (hour, sample) in samples {
        let local = hour * 3_600 + offset;
        let day = local.div_euclid(86_400);
        // Edge UTC hours overlapping the span boundary (non-hour
        // offsets) fall outside and are skipped rather than split.
        if day < start_day || day > end_day {
            continue;
        }
        add_hour_totals(by_day.entry(day).or_default(), sample);
        // Multi-day spans aggregate into the hour-of-day pattern:
        // same 24 buckets, totals summed across every day in range.
        let wall_hour = local.rem_euclid(86_400) / 3_600;
        add_hour_totals(by_hour.entry(wall_hour).or_default(), sample);
    }
    let mut local_totals = AnalyticsTotals::default();
    let mut local_days = Vec::new();
    for (day, day_totals) in &by_day {
        add_hour_totals(&mut local_totals, day_totals);
        local_days.push(AnalyticsDayRow {
            day: *day,
            totals: day_totals.clone(),
        });
    }
    let mut hours = Vec::new();
    for hour in 0..24 {
        hours.push(AnalyticsHourRow {
            hour,
            totals: by_hour.get(&hour).cloned().unwrap_or_default(),
        });
    }
    LocalFrame {
        totals: local_totals,
        days: local_days,
        hours,
    }
}

/// Legacy UTC totals from the daily table over `[query_lo, query_hi]`.
fn daily_totals(
    connection: &Connection,
    creator_unique_id: &str,
    query_lo: i64,
    query_hi: i64,
) -> Result<AnalyticsTotals, DatabaseError> {
    Ok(connection.query_row(
        "SELECT
            COALESCE(SUM(chats), 0), COALESCE(SUM(gift_events), 0),
            COALESCE(SUM(gifts), 0), COALESCE(SUM(diamonds), 0),
            COALESCE(SUM(like_events), 0), COALESCE(SUM(likes), 0),
            COALESCE(SUM(joins), 0), COALESCE(SUM(follows), 0),
            COALESCE(SUM(shares), 0), COALESCE(MAX(peak_viewers), 0)
         FROM analytics_daily
         WHERE creator_unique_id = ?1 AND day BETWEEN ?2 AND ?3",
        params![creator_unique_id, query_lo, query_hi],
        |row| {
            Ok(AnalyticsTotals {
                chats: row.get(0)?,
                gift_events: row.get(1)?,
                gifts: row.get(2)?,
                diamonds: row.get(3)?,
                like_events: row.get(4)?,
                likes: row.get(5)?,
                joins: row.get(6)?,
                follows: row.get(7)?,
                shares: row.get(8)?,
                peak_viewers: row.get(9)?,
            })
        },
    )?)
}

/// Legacy UTC day rows from the daily table over `[query_lo, query_hi]`.
fn daily_rows(
    connection: &Connection,
    creator_unique_id: &str,
    query_lo: i64,
    query_hi: i64,
) -> Result<Vec<AnalyticsDayRow>, DatabaseError> {
    let mut days_statement = connection.prepare(
        "SELECT day, chats, gift_events, gifts, diamonds, like_events, likes,
                joins, follows, shares, peak_viewers
         FROM analytics_daily
         WHERE creator_unique_id = ?1 AND day BETWEEN ?2 AND ?3
         ORDER BY day ASC",
    )?;
    let rows = days_statement
        .query_map(params![creator_unique_id, query_lo, query_hi], |row| {
            Ok(AnalyticsDayRow {
                day: row.get(0)?,
                totals: AnalyticsTotals {
                    chats: row.get(1)?,
                    gift_events: row.get(2)?,
                    gifts: row.get(3)?,
                    diamonds: row.get(4)?,
                    like_events: row.get(5)?,
                    likes: row.get(6)?,
                    joins: row.get(7)?,
                    follows: row.get(8)?,
                    shares: row.get(9)?,
                    peak_viewers: row.get(10)?,
                },
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// The most active viewers of the UTC day window, without avatars.
fn top_viewers(
    connection: &Connection,
    creator_unique_id: &str,
    window_lo: i64,
    window_hi: i64,
    limit: i64,
) -> Result<Vec<AnalyticsTopViewer>, DatabaseError> {
    let mut viewers_statement = connection.prepare(
        "SELECT unique_id,
                SUM(chats), SUM(gifts), SUM(diamonds), SUM(likes), SUM(shares),
                SUM(chats + gifts + likes + shares), MAX(last_seen)
         FROM viewer_daily
         WHERE creator_unique_id = ?1 AND day BETWEEN ?2 AND ?3
         GROUP BY unique_id
         ORDER BY SUM(chats + gifts + likes + shares) DESC, MAX(last_seen) DESC
         LIMIT ?4",
    )?;
    let top_viewers = viewers_statement
        .query_map(
            params![creator_unique_id, window_lo, window_hi, limit],
            |row| {
                Ok(AnalyticsTopViewer {
                    unique_id: row.get(0)?,
                    chats: row.get(1)?,
                    gifts: row.get(2)?,
                    diamonds: row.get(3)?,
                    likes: row.get(4)?,
                    shares: row.get(5)?,
                    interactions: row.get(6)?,
                    last_seen: row.get(7)?,
                    avatar_url: None,
                })
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(top_viewers)
}

/// Retention split over the same window as the contributors ranking.
/// "New" means no viewer_daily row before the range start: their
/// first-ever interaction happened inside the requested span.
fn audience(
    connection: &Connection,
    creator_unique_id: &str,
    window_lo: i64,
    window_hi: i64,
) -> Result<AnalyticsAudience, DatabaseError> {
    let active_viewers: i64 = connection.query_row(
        "SELECT COUNT(DISTINCT unique_id) FROM viewer_daily
         WHERE creator_unique_id = ?1 AND day BETWEEN ?2 AND ?3",
        params![creator_unique_id, window_lo, window_hi],
        |row| row.get(0),
    )?;
    let new_viewers: i64 = connection.query_row(
        "SELECT COUNT(DISTINCT unique_id) FROM viewer_daily
         WHERE creator_unique_id = ?1 AND day BETWEEN ?2 AND ?3
           AND unique_id NOT IN (
             SELECT unique_id FROM viewer_daily
             WHERE creator_unique_id = ?1 AND day < ?4
           )",
        params![creator_unique_id, window_lo, window_hi, window_lo],
        |row| row.get(0),
    )?;
    Ok(AnalyticsAudience {
        active_viewers,
        new_viewers,
    })
}

/// Broadcast rows overlapping the span. Counter totals reuse the
/// in-memory hourly samples: an hour overlapping the session window
/// attributes its whole count, exact when the creator is offline
/// outside sessions and approximate at the edges otherwise.
fn session_rows(
    connection: &Connection,
    creator_unique_id: &str,
    offset: i64,
    start_day: i64,
    end_day: i64,
    samples: &[(i64, AnalyticsTotals)],
) -> Result<Vec<AnalyticsSessionRow>, DatabaseError> {
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or(0);
    let mut sessions_statement = connection.prepare(
        "SELECT started_at, ended_at, peak_viewers FROM live_sessions
         WHERE creator_unique_id = ?1
           AND CAST((started_at + ?2) / 86400 AS INTEGER) BETWEEN ?3 AND ?4
         ORDER BY started_at DESC
         LIMIT 200",
    )?;
    let session_list = sessions_statement
        .query_map(
            params![creator_unique_id, offset, start_day, end_day],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, Option<i64>>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            },
        )?
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .map(|(started_at, ended_at, peak_viewers)| {
            let end = ended_at.unwrap_or(now_secs);
            let mut totals = AnalyticsTotals::default();
            for (hour, sample) in samples {
                let hour_start = hour * 3_600;
                if hour_start < end && hour_start + 3_600 > started_at {
                    add_hour_totals(&mut totals, sample);
                }
            }
            AnalyticsSessionRow {
                started_at,
                ended_at,
                peak_viewers,
                totals,
            }
        })
        .collect();
    Ok(session_list)
}

/// Hour-of-day totals of UTC hourly samples, always 24 buckets.
fn utc_hour_pattern(samples: &[(i64, AnalyticsTotals)]) -> Vec<AnalyticsHourRow> {
    use std::collections::BTreeMap;
    let mut by_hour: BTreeMap<i64, AnalyticsTotals> = BTreeMap::new();
    for (hour, sample) in samples {
        let wall_hour = hour.rem_euclid(24);
        add_hour_totals(by_hour.entry(wall_hour).or_default(), sample);
    }
    (0..24)
        .map(|wall_hour| AnalyticsHourRow {
            hour: wall_hour,
            totals: by_hour.get(&wall_hour).cloned().unwrap_or_default(),
        })
        .collect()
}
