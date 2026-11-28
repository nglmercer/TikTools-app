//! Host-owned live platform ingestion.
//!
//! Provider plugins supply bounded, declarative batches. This module is the
//! trust boundary: it validates shape and capability, binds the emitting
//! plugin as platform owner, assigns sessions/timestamps/authority, then
//! projects accepted events into feed, automation, points and analytics.

// Keep this module independent from provider crates. `tiktools_live` is the
// versioned contract shared with external plugin implementations.
use crate::{recover_mutex, AppCore};
use std::collections::BTreeMap;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tiktools_live::{LiveEnvelope, PlatformSessionSnapshot, SessionState, INGEST_EVENT_TYPE};

mod ingest;
mod project;
mod validate;

const DEDUP_CAPACITY: usize = 50_000;
const DEDUP_TTL: std::time::Duration = std::time::Duration::from_secs(600);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct DedupKey {
    platform: String,
    channel: String,
    session: String,
    event_type: &'static str,
    source: String,
}

#[derive(Debug, Clone)]
struct PlatformSession {
    snapshot: PlatformSessionSnapshot,
    ended: bool,
}

#[derive(Default)]
pub(crate) struct LivePlatformService {
    sessions: Mutex<BTreeMap<(String, String), PlatformSession>>,
    dedup: Mutex<(HashMap<DedupKey, Instant>, VecDeque<DedupKey>)>,
    owner: Mutex<Option<std::sync::Weak<AppCore>>>,
}

impl LivePlatformService {
    fn set_owner(&self, owner: &Arc<AppCore>) {
        *recover_mutex(&self.owner, "live platform owner") = Some(Arc::downgrade(owner));
    }

    fn owner(&self) -> Option<Arc<AppCore>> {
        recover_mutex(&self.owner, "live platform owner")
            .as_ref()
            .and_then(std::sync::Weak::upgrade)
    }

    fn end_plugin_sessions(&self, plugin_id: &str) -> Vec<PlatformSessionSnapshot> {
        let mut sessions = recover_mutex(&self.sessions, "live platform sessions");
        let keys = sessions
            .keys()
            .filter(|(plugin, _)| plugin == plugin_id)
            .cloned()
            .collect::<Vec<_>>();
        let mut ended = Vec::new();
        for key in keys {
            if sessions.get(&key).is_some_and(|session| session.ended) {
                // SessionEnd marks the session before awaiting analytics. Leave
                // it in place so that in-flight path remains responsible for
                // dispatching exactly one disconnect and removing the session.
                continue;
            }
            if let Some(mut session) = sessions.remove(&key) {
                session.snapshot.state = SessionState::Disconnected;
                session.snapshot.updated_at = tiktools_live::now_millis();
                ended.push(session.snapshot);
            }
        }
        ended
    }

    fn duplicate(&self, event: &LiveEnvelope) -> bool {
        let Some(source) = event
            .source_event_id
            .as_deref()
            .filter(|source| !source.is_empty())
        else {
            return false;
        };
        let key = DedupKey {
            platform: event.platform.clone(),
            channel: event.channel.id.clone(),
            session: event.session_id.clone(),
            event_type: event.payload.event_type(),
            source: source.to_owned(),
        };
        let mut seen = recover_mutex(&self.dedup, "live platform dedup");
        while let Some(front) = seen.1.front().cloned() {
            if seen.0.len() < DEDUP_CAPACITY
                && seen
                    .0
                    .get(&front)
                    .is_some_and(|at| at.elapsed() < DEDUP_TTL)
            {
                break;
            }
            seen.1.pop_front();
            seen.0.remove(&front);
        }
        if seen.0.contains_key(&key) {
            return true;
        }
        seen.0.insert(key.clone(), Instant::now());
        seen.1.push_back(key);
        false
    }
}

pub(crate) fn is_live_ingest_event(event_type: &str) -> bool {
    event_type == INGEST_EVENT_TYPE
}

#[cfg(test)]
mod tests;
