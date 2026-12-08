//! Bounded cumulative counters, after replay admission. Originals are never
//! replaced. Combo identity is independent of message identity and delivery.
#[cfg(feature = "native-tiktok")]
use crate::helpers::clean_unique_id;
use crate::helpers::LiveContext;
use crate::recover_mutex;
#[cfg(feature = "native-tiktok")]
use crate::NativeLiveEvent;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};
use tiktools_tiktok::events::CanonicalLiveEvent;
const CAPACITY: usize = 4096;
const RETENTION: Duration = Duration::from_secs(300);
const LIKE_LEADERBOARD_LIMIT: usize = 10;
const LIKE_WIDGET_LIMIT: usize = 500;

#[derive(Clone)]
struct LikeIdentity {
    unique_id: String,
    nickname: String,
    avatar_url: Option<String>,
}
type ComboKey = (String, String, u64, u64, u64);
#[derive(Default)]
pub(crate) struct LiveTotals(Mutex<State>);
#[derive(Default)]
struct State {
    combos: HashMap<ComboKey, (u64, u64, Instant)>,
    unknown_methods: std::collections::BTreeMap<String, u64>,
    // Global counters serve existing automation; per-user scores and order
    // are owned by the shared aggregation primitive.
    likes: HashMap<(String, String), u64>,
    like_rankings: HashMap<(String, String), tiktools_aggregation::Aggregation>,
    like_participants: usize,
    like_identities: HashMap<(String, String, String), LikeIdentity>,
    like_revision: u64,
    like_degraded_scopes: std::collections::HashSet<(String, String)>,
    like_untracked_scope_failure: bool,
    like_unknown_ingress_loss: bool,
    untracked: u64,
    like_overflow: u64,
    untracked_combos: u64,
}
impl LiveTotals {
    /// Account observed increments immediately. Finalization is a zero delta
    /// when all progress was received, so losing it never loses earned units.
    /// Keep completed combos as tombstones for the same replay retention window.
    pub(crate) fn observe(&self, event: &NativeLiveEvent, context: Option<&LiveContext>) -> Value {
        let mut state = recover_mutex(&self.0, "LIVE totals");
        let creator = context.map_or("", |c| c.unique_id.as_str()).to_owned();
        let room = context.map_or("", |c| c.room_id.as_str()).to_owned();
        match &event.base {
            CanonicalLiveEvent::Gift(gift) => {
                let count = gift.repeat_count.max(gift.combo_count).max(1);
                let mut delta = count;
                let mut cumulative = count;
                let price = event.gift_diamond_count().unwrap_or(gift.diamond_count);
                let mut diamonds = count.saturating_mul(price);
                // groupId plus stable sender/gift IDs is positive combo evidence,
                // including when the catalog has no streakability metadata.
                if gift.group_id != 0 && gift.user.id != 0 && gift.gift_id != 0 {
                    state
                        .combos
                        .retain(|_, (_, _, at)| at.elapsed() < RETENTION);
                    let key = (creator, room, gift.user.id, gift.gift_id, gift.group_id);
                    if !state.combos.contains_key(&key) && state.combos.len() >= CAPACITY {
                        state.untracked_combos += 1;
                        // Preserve the original packet, but never guess a delta
                        // after forgetting a still-retained combo's high water.
                        return Value::Null;
                    }
                    let entry = state.combos.entry(key).or_insert((0, 0, Instant::now()));
                    delta = count.saturating_sub(entry.0);
                    entry.0 = entry.0.max(count);
                    cumulative = entry.0;
                    let target = entry.0.saturating_mul(price);
                    diamonds = target.saturating_sub(entry.1);
                    entry.1 = entry.1.max(target);
                    entry.2 = Instant::now();
                }
                json!({"increment": delta, "cumulative": cumulative, "diamonds": diamonds})
            }
            CanonicalLiveEvent::Like(like) => {
                let untracked_before = state.untracked;
                let user = if like.user.id != 0 {
                    like.user.id.to_string()
                } else {
                    like.user.unique_id.clone()
                };
                let scope = (creator.clone(), room.clone());
                let global = if !state.likes.contains_key(&scope)
                    && state.likes.len() + state.like_participants >= CAPACITY
                {
                    state.untracked += 1;
                    Value::Null
                } else {
                    let total = state.likes.entry(scope.clone()).or_default();
                    let previous = *total;
                    match total.checked_add(like.count) {
                        Some(next) => {
                            *total = next;
                            json!({"previous": previous, "total": next})
                        }
                        None => {
                            state.untracked += 1;
                            state.like_overflow += 1;
                            Value::Null
                        }
                    }
                };
                let user_total = if user.is_empty() {
                    None
                } else {
                    let previous = state
                        .like_rankings
                        .get(&scope)
                        .and_then(|ranking| ranking.score(&user));
                    if previous.is_none() && state.likes.len() + state.like_participants >= CAPACITY
                    {
                        state.untracked += 1;
                        Some(Value::Null)
                    } else if like.count == 0 {
                        Some(
                            json!({"previous": previous.unwrap_or(0), "total": previous.unwrap_or(0)}),
                        )
                    } else {
                        let ranking = state
                            .like_rankings
                            .entry(scope.clone())
                            .or_insert_with(|| tiktools_aggregation::Aggregation::new(CAPACITY));
                        match ranking.apply(&user, like.count, 1) {
                            Ok(()) => {
                                let total = ranking.score(&user).expect("positive accepted score");
                                if previous.is_none() {
                                    state.like_participants += 1;
                                }
                                state.like_identities.insert(
                                    (creator, room, user.clone()),
                                    LikeIdentity {
                                        unique_id: clean_unique_id(&like.user.unique_id)
                                            .unwrap_or_else(|| user.clone()),
                                        nickname: like.user.nickname.clone(),
                                        avatar_url: like.user.avatar_url.clone(),
                                    },
                                );
                                state.like_revision = state.like_revision.saturating_add(1);
                                Some(json!({"previous": previous.unwrap_or(0), "total": total}))
                            }
                            Err(error) => {
                                state.untracked += 1;
                                if error == tiktools_aggregation::Error::Overflow {
                                    state.like_overflow += 1;
                                }
                                Some(Value::Null)
                            }
                        }
                    }
                };
                if state.untracked != untracked_before {
                    let changed = if state.likes.contains_key(&scope)
                        && (state.like_degraded_scopes.contains(&scope)
                            || state.like_degraded_scopes.len() < CAPACITY)
                    {
                        state.like_degraded_scopes.insert(scope)
                    } else if state.likes.contains_key(&scope) && !state.like_unknown_ingress_loss {
                        state.like_unknown_ingress_loss = true;
                        true
                    } else if !state.like_untracked_scope_failure {
                        state.like_untracked_scope_failure = true;
                        true
                    } else {
                        false
                    };
                    if changed {
                        state.like_revision = state.like_revision.saturating_add(1);
                    }
                }
                json!({"global": global, "user": user_total})
            }
            CanonicalLiveEvent::Unknown { .. } => {
                let method: String = event
                    .method()
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .take(96)
                    .collect();
                if state.unknown_methods.contains_key(&method) || state.unknown_methods.len() < 64 {
                    *state.unknown_methods.entry(method).or_default() += 1;
                } else {
                    *state.unknown_methods.entry("other".into()).or_default() += 1;
                }
                Value::Null
            }
            _ => Value::Null,
        }
    }
    /// Current authoritative per-viewer like ranking for one creator/room.
    /// This is independent of the lossy UI feed, points and TikTok snapshots.
    /// A native ingress drop may contain likes even when its payload is not
    /// available. Keep the loss sticky for the affected scope.
    pub(crate) fn mark_like_ingress_loss(&self, context: Option<&LiveContext>) {
        let mut state = recover_mutex(&self.0, "LIVE like leaderboard");
        let changed = match context {
            Some(context)
                if state.like_degraded_scopes.len() < CAPACITY
                    || state
                        .like_degraded_scopes
                        .contains(&(context.unique_id.clone(), context.room_id.clone())) =>
            {
                state
                    .like_degraded_scopes
                    .insert((context.unique_id.clone(), context.room_id.clone()))
            }
            _ if !state.like_unknown_ingress_loss => {
                state.like_unknown_ingress_loss = true;
                true
            }
            _ => false,
        };
        if changed {
            state.like_revision = state.like_revision.saturating_add(1);
        }
    }

    /// A local failure is scoped to a tracked room. If capacity prevented a
    /// room from being tracked, unknown rooms are conservatively incomplete.
    pub(crate) fn like_integrity_status(&self, context: &LiveContext) -> &'static str {
        let state = recover_mutex(&self.0, "LIVE like leaderboard");
        let scope = (context.unique_id.clone(), context.room_id.clone());
        if state.like_unknown_ingress_loss
            || state.like_degraded_scopes.contains(&scope)
            || (state.like_untracked_scope_failure && !state.likes.contains_key(&scope))
        {
            "degraded"
        } else {
            "unknown"
        }
    }
    pub(crate) fn like_revision(&self) -> u64 {
        recover_mutex(&self.0, "LIVE like leaderboard").like_revision
    }
    pub(crate) fn like_leaderboard(&self, context: &LiveContext) -> Vec<Value> {
        self.like_leaderboard_with_limit(context, LIKE_LEADERBOARD_LIMIT)
            .1
    }

    /// Top-ten membership check for the per-packet publication decision.
    /// Most like packets come from viewers outside the visible leaders, so
    /// they must not pay for ten JSON rows that are immediately discarded.
    pub(crate) fn like_user_in_leaderboard(&self, context: &LiveContext, user_key: &str) -> bool {
        let state = recover_mutex(&self.0, "LIVE like leaderboard");
        state
            .like_rankings
            .get(&(context.unique_id.clone(), context.room_id.clone()))
            .is_some_and(|ranking| ranking.is_in_top(user_key, LIKE_LEADERBOARD_LIMIT))
    }

    /// Bounded wider projection for widgets. Revision is a process-local
    /// presentation token, not durable accounting identity.
    pub(crate) fn like_leaderboard_with_limit(
        &self,
        context: &LiveContext,
        limit: usize,
    ) -> (u64, Vec<Value>) {
        let state = recover_mutex(&self.0, "LIVE like leaderboard");
        let key = (context.unique_id.clone(), context.room_id.clone());
        let leaders = state.like_rankings.get(&key).into_iter()
            .flat_map(|ranking| ranking.snapshot(limit.min(LIKE_WIDGET_LIMIT)).entries)
            .filter_map(|entry| {
                let identity = state.like_identities.get(&(key.0.clone(), key.1.clone(), entry.key.clone()))?;
                let mut item = json!({"rank": entry.rank, "score": entry.score, "uniqueId": identity.unique_id, "nickname": identity.nickname, "userId": entry.key});
                if let Some(url) = &identity.avatar_url { item["avatarUrl"] = json!(url); }
                Some(item)
            }).collect();
        (state.like_revision, leaders)
    }

    pub(crate) fn diagnostics(&self) -> Value {
        let state = recover_mutex(&self.0, "LIVE totals");
        json!({"untrackedCombos": state.untracked_combos, "untrackedLikeScopes": state.untracked, "likeOverflow": state.like_overflow, "unknownMethods": state.unknown_methods, "combos": state.combos.len(), "likeScopes": state.likes.len() + state.like_participants, "capacity": CAPACITY, "retentionSeconds": RETENTION.as_secs()})
    }
}

#[cfg(test)]
mod integration_tests;
#[cfg(test)]
mod like_tests;
#[cfg(test)]
mod tests;
