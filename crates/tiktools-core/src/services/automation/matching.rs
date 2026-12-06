//! One atomic index binds matching to the exact event and action definitions.
use super::authority::owner_record_allowed;
use super::filters::{event_record_matches, event_record_outcome, number_u64, FilterOutcome};
use super::snapshot::trigger_allowed;
use super::{
    recover_rwlock_read, AutomationService, BTreeMap, BehaviorIndex, MatchedAction, MatchedRecord,
    Value,
};

impl AutomationService {
    pub fn matching_events(&self, event: &Value) -> Vec<Value> {
        self.matching_records(event)
            .into_iter()
            .map(|r| r.definition)
            .collect()
    }
    pub(crate) fn matching_records(&self, event: &Value) -> Vec<MatchedRecord> {
        self.matching_records_for_input(event, false, false)
    }

    /// Matches only event rules carrying at least one enabled `core.decision`
    /// action. Decision admission uses this narrowed candidate set so ordinary
    /// automation filters never run in the pre-publication lane.
    pub(crate) fn matching_decision_records(&self, event: &Value) -> Vec<MatchedRecord> {
        self.matching_records_for_input(event, false, true)
    }
    #[cfg(feature = "persistence")]
    pub(crate) fn matching_records_scoped(&self, event: &Value) -> Vec<MatchedRecord> {
        self.matching_records_for_input(
            &crate::services::automation_approval_policy::project_event(event),
            true,
            false,
        )
    }
    fn matching_records_for_input(
        &self,
        event: &Value,
        scoped: bool,
        decision_only: bool,
    ) -> Vec<MatchedRecord> {
        let index = recover_rwlock_read(&self.index, "automation index");
        let Some(catalog_epoch) = index.catalog_epoch else {
            return Vec::new();
        };
        let Some(trigger) = event.get("type").and_then(Value::as_str) else {
            return Vec::new();
        };
        let direct = index.events_by_trigger.get(trigger);
        let aliased = tiktools_live::canonical_trigger(trigger)
            .filter(|canonical| *canonical != trigger)
            .and_then(|canonical| index.events_by_trigger.get(canonical));
        if direct.is_none() && aliased.is_none() {
            return Vec::new();
        }
        let candidates = direct
            .into_iter()
            .flatten()
            .chain(aliased.into_iter().flatten());
        let mut projected_input = None;
        candidates
            .filter_map(|id| {
                let r = index.events.get(id)?;
                if r.generation.is_none()
                    || r.definition.get("enabled").and_then(Value::as_bool) != Some(true)
                    || !trigger_allowed(
                        r.definition.get("trigger").and_then(Value::as_str),
                        &index.trigger_owners,
                        &index.enabled_plugins,
                    )
                    || !input_source_allowed(&index, &r.definition, scoped)
                    || (scoped && !public_filter_paths(&r.definition))
                    || (decision_only && !record_has_decision_action(&index, &r.definition))
                {
                    return None;
                }
                let owner = owner_record_allowed(&index, &r.definition);
                #[cfg(feature = "persistence")]
                let approval = if owner {
                    None
                } else {
                    super::approval::candidate_for_primary(
                        &index,
                        crate::collaboration::AutomationFamily::Event,
                        &r.definition,
                    )
                };
                #[cfg(feature = "persistence")]
                if !owner && approval.is_none() {
                    return None;
                }
                #[cfg(not(feature = "persistence"))]
                if !owner {
                    return None;
                }
                // `core.decision` changes global enforcement planes (feed,
                // speech, automation and points). It is deliberately outside
                // delegated reusable execution, so delegated/approved records
                // must never become moderation authority through the decision
                // shortcut even though ordinary approved effects can execute.
                if decision_only && !owner {
                    return None;
                }
                let outcome =
                    record_event_outcome_cached(&index, &r.definition, event, &mut projected_input);
                if !outcome.matched {
                    return None;
                }
                Some(MatchedRecord {
                    definition: r.definition.clone(),
                    generation: r.generation,
                    catalog_epoch,
                    actions: select_actions(&index, &r.definition),
                    captures: outcome.captures,
                    #[cfg(feature = "persistence")]
                    approval,
                })
            })
            .collect()
    }
    /// Capture possible reusable grants without granting authority. Dispatch
    /// resolves every saved subject before claiming a cooldown or executing.
    #[cfg(feature = "persistence")]
    pub(crate) fn matching_reusable_candidates(
        &self,
        event: &Value,
        scoped: bool,
    ) -> Vec<MatchedRecord> {
        let index = recover_rwlock_read(&self.index, "automation index");
        let Some(catalog_epoch) = index.catalog_epoch else {
            return Vec::new();
        };
        let projected = crate::services::automation_approval_policy::project_event(event);
        let Some(trigger) = projected.get("type").and_then(Value::as_str) else {
            return Vec::new();
        };
        let direct = index.events_by_trigger.get(trigger);
        let aliased = tiktools_live::canonical_trigger(trigger)
            .filter(|canonical| *canonical != trigger)
            .and_then(|canonical| index.events_by_trigger.get(canonical));
        if direct.is_none() && aliased.is_none() {
            return Vec::new();
        }
        direct
            .into_iter()
            .flatten()
            .chain(aliased.into_iter().flatten())
            .filter_map(|id| {
                let r = index.events.get(id)?;
                if r.generation.is_none()
                    || r.definition.get("enabled").and_then(Value::as_bool) != Some(true)
                    || !trigger_allowed(
                        r.definition.get("trigger").and_then(Value::as_str),
                        &index.trigger_owners,
                        &index.enabled_plugins,
                    )
                    || record_authorized(&index, &r.definition)
                    || !public_filter_paths(&r.definition)
                {
                    return None;
                }
                let outcome = event_record_outcome(&r.definition, &projected);
                if !outcome.matched {
                    return None;
                }
                let candidate = super::approval::reusable_candidate_for_primary(
                    &index,
                    crate::collaboration::AutomationFamily::Event,
                    id,
                )?;
                if !scoped && candidate.requires_scoped_input() {
                    return None;
                }
                Some(MatchedRecord {
                    definition: r.definition.clone(),
                    generation: r.generation,
                    catalog_epoch,
                    actions: select_actions(&index, &r.definition),
                    captures: outcome.captures,
                    approval: Some(candidate),
                })
            })
            .collect()
    }
    pub(crate) fn manual_record(&self, record: &Value) -> Option<MatchedRecord> {
        let index = recover_rwlock_read(&self.index, "automation index");
        if !record_authorized(&index, record) {
            return None;
        }
        let generation = if owner_record_allowed(&index, record) {
            None
        } else {
            Some(index.events.get(record.get("id")?.as_str()?)?.generation?)
        };
        Some(MatchedRecord {
            definition: record.clone(),
            generation,
            catalog_epoch: index.catalog_epoch?,
            actions: select_actions(&index, record),
            // Manual drafts evaluate against the event at dispatch time; the
            // record itself carries no captures until then.
            captures: BTreeMap::new(),
            #[cfg(feature = "persistence")]
            approval: record_approval(&index, record),
        })
    }
    pub fn event_record_matches(&self, record: &Value, event: &Value) -> bool {
        event_record_matches(record, event)
    }
    /// Approved filters see the same public scalar projection as renderers.
    /// Unknown/private paths resolve to absence and cannot influence outcomes.
    pub(crate) fn runtime_event_record_matches(&self, record: &Value, event: &Value) -> bool {
        self.scoped_event(record, event)
            .is_some_and(|event| event_record_matches(record, &event))
    }
    /// `match.*` captures of an ad-hoc (manual/test) record against one event,
    /// honoring the same Owner-vs-projected split as `scoped_event`. Empty
    /// when the record does not match or is not authorized.
    pub(crate) fn match_captures_for(
        &self,
        record: &Value,
        event: &Value,
    ) -> BTreeMap<String, String> {
        let Some(scoped) = self.scoped_event(record, event) else {
            return BTreeMap::new();
        };
        let outcome = event_record_outcome(record, &scoped);
        if outcome.matched {
            outcome.captures
        } else {
            BTreeMap::new()
        }
    }
    pub(super) fn scoped_event<'a>(
        &self,
        record: &Value,
        event: &'a Value,
    ) -> Option<std::borrow::Cow<'a, Value>> {
        let index = recover_rwlock_read(&self.index, "automation index");
        if !record_authorized(&index, record) {
            return None;
        }
        if owner_record_allowed(&index, record) {
            return Some(std::borrow::Cow::Borrowed(event));
        }
        #[cfg(feature = "persistence")]
        return Some(std::borrow::Cow::Owned(
            crate::services::automation_approval_policy::project_event(event),
        ));
        #[cfg(not(feature = "persistence"))]
        None
    }
    /// Compatibility body check. Actual queued execution additionally uses an
    /// unforgeable host-side generation token, including delete/recreate ABA.
    pub fn is_record_live(&self, record: &Value) -> bool {
        let index = recover_rwlock_read(&self.index, "automation index");
        record
            .get("id")
            .and_then(Value::as_str)
            .and_then(|id| index.events.get(id))
            .is_some_and(|r| {
                r.generation.is_some() && r.definition == *record && record_allowed(&index, record)
            })
    }
    pub(crate) fn is_match_live(&self, record: &MatchedRecord) -> bool {
        let index = recover_rwlock_read(&self.index, "automation index");
        if index.catalog_epoch != Some(record.catalog_epoch)
            || !matched_record_authorized(&index, record)
            || !record_approval_current(&index, record)
        {
            return false;
        }
        if let Some(generation) = record.generation {
            if !record
                .definition
                .get("id")
                .and_then(Value::as_str)
                .and_then(|id| index.events.get(id))
                .is_some_and(|r| {
                    r.generation == Some(generation)
                        && r.definition == record.definition
                        && matched_record_allowed(&index, record)
                })
            {
                return false;
            }
        }
        record.actions.iter().all(|a| {
            a.definition
                .get("id")
                .and_then(Value::as_str)
                .and_then(|id| index.actions.get(id))
                .is_some_and(|r| {
                    r.generation == Some(a.generation)
                        && r.definition.get("enabled").and_then(Value::as_bool) != Some(false)
                })
        })
    }
    pub(crate) fn is_step_live(&self, record: &MatchedRecord, action: &MatchedAction) -> bool {
        let index = recover_rwlock_read(&self.index, "automation index");
        if index.catalog_epoch != Some(record.catalog_epoch)
            || !matched_record_authorized(&index, record)
            || !record_approval_current(&index, record)
        {
            return false;
        }
        if let Some(generation) = record.generation {
            if !record
                .definition
                .get("id")
                .and_then(Value::as_str)
                .and_then(|id| index.events.get(id))
                .is_some_and(|r| {
                    r.generation == Some(generation)
                        && r.definition == record.definition
                        && matched_record_allowed(&index, record)
                })
            {
                return false;
            }
        }
        if !record.actions.iter().any(|selected| {
            selected.generation == action.generation && selected.definition == action.definition
        }) {
            return false;
        }
        action
            .definition
            .get("id")
            .and_then(Value::as_str)
            .and_then(|id| index.actions.get(id))
            .is_some_and(|r| {
                r.generation == Some(action.generation)
                    && r.definition.get("enabled").and_then(Value::as_bool) != Some(false)
            })
    }
    pub fn actions_for_event(&self, record: &Value) -> Vec<Value> {
        let index = recover_rwlock_read(&self.index, "automation index");
        if !record_authorized(&index, record) {
            return Vec::new();
        }
        select_actions(&index, record)
            .into_iter()
            .map(|a| a.definition)
            .collect()
    }
    pub fn emit_depth(&self, event: &Value) -> u64 {
        let index = recover_rwlock_read(&self.index, "automation index");
        let tracked = event
            .get("type")
            .and_then(Value::as_str)
            .is_some_and(|t| t == "plugin.emit" || index.trigger_owners.contains_key(t));
        if !tracked {
            return 0;
        }
        event
            .get("data")
            .and_then(|v| v.get("depth"))
            .and_then(number_u64)
            .unwrap_or_default()
    }
}

fn input_source_allowed(index: &BehaviorIndex, record: &Value, scoped: bool) -> bool {
    #[cfg(feature = "persistence")]
    return scoped
        || record_approval(index, record).is_none_or(|approval| !approval.requires_scoped_input());
    #[cfg(not(feature = "persistence"))]
    {
        let _ = (index, record);
        !scoped
    }
}

/// Reject private/unknown filter paths before evaluating even negative or
/// absence predicates. Scoped input cannot cause an Owner rule to inspect
/// arbitrary fields by selecting a permissive operator.
pub(crate) fn public_filter_paths(record: &Value) -> bool {
    let path_public = |filter: &Value| {
        let Some(raw) = filter.get("path").and_then(Value::as_str) else {
            return false;
        };
        if raw.len() > 256 {
            return false;
        }
        let raw = raw
            .trim()
            .trim_start_matches("{{")
            .trim_end_matches("}}")
            .trim();
        let path = raw.strip_prefix("event.").unwrap_or(raw);
        let path = path.strip_prefix("event").unwrap_or(path);
        let parts = path
            .trim_matches('.')
            .split('.')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>();
        !parts.is_empty()
            && !parts[0].starts_with("event")
            && crate::collaboration::PUBLIC_EFFECT_RENDER_FIELDS
                .contains(&format!("event.{}", parts.join(".")).as_str())
    };
    if let Some(filters) = record.get("filters") {
        let Some(filters) = filters.as_array() else {
            return false;
        };
        if filters.len() > 256 || !filters.iter().all(path_public) {
            return false;
        }
    }
    if let Some(groups) = record.get("anyOf") {
        let Some(groups) = groups.as_array() else {
            return false;
        };
        return groups.iter().all(|group| {
            group
                .as_array()
                .is_some_and(|items| items.len() <= 12 && items.iter().all(path_public))
        });
    }
    true
}
fn record_allowed(index: &BehaviorIndex, record: &Value) -> bool {
    record_authorized(index, record)
        && record.get("enabled").and_then(Value::as_bool) == Some(true)
        && trigger_allowed(
            record.get("trigger").and_then(Value::as_str),
            &index.trigger_owners,
            &index.enabled_plugins,
        )
}
fn matched_record_authorized(index: &BehaviorIndex, record: &MatchedRecord) -> bool {
    #[cfg(feature = "persistence")]
    return record_authorized(index, &record.definition)
        || record.approval.as_ref().is_some_and(|candidate| {
            candidate.is_reusable() && super::approval::candidate_current(index, candidate)
        });
    #[cfg(not(feature = "persistence"))]
    record_authorized(index, &record.definition)
}
fn matched_record_allowed(index: &BehaviorIndex, record: &MatchedRecord) -> bool {
    matched_record_authorized(index, record)
        && record.definition.get("enabled").and_then(Value::as_bool) == Some(true)
        && trigger_allowed(
            record.definition.get("trigger").and_then(Value::as_str),
            &index.trigger_owners,
            &index.enabled_plugins,
        )
}
fn record_approval_current(index: &BehaviorIndex, record: &MatchedRecord) -> bool {
    #[cfg(feature = "persistence")]
    return record
        .approval
        .as_ref()
        .is_none_or(|candidate| super::approval::candidate_current(index, candidate));
    #[cfg(not(feature = "persistence"))]
    {
        let _ = (index, record);
        true
    }
}
fn record_authorized(index: &BehaviorIndex, record: &Value) -> bool {
    #[cfg(feature = "persistence")]
    return owner_record_allowed(index, record)
        || super::approval::candidate_for_primary(
            index,
            crate::collaboration::AutomationFamily::Event,
            record,
        )
        .is_some();
    #[cfg(not(feature = "persistence"))]
    owner_record_allowed(index, record)
}
#[cfg(feature = "persistence")]
fn record_approval(
    index: &BehaviorIndex,
    record: &Value,
) -> Option<super::approval::ApprovalCandidate> {
    if owner_record_allowed(index, record) {
        return None;
    }
    super::approval::candidate_for_primary(
        index,
        crate::collaboration::AutomationFamily::Event,
        record,
    )
}
/// Evaluates a candidate once. Owner records see the input envelope;
/// delegated records share one public projection computed lazily for the
/// whole matching pass instead of once per record (and twice per match).
fn record_event_outcome_cached(
    index: &BehaviorIndex,
    record: &Value,
    event: &Value,
    projected_input: &mut Option<Value>,
) -> FilterOutcome {
    if owner_record_allowed(index, record) {
        return event_record_outcome(record, event);
    }
    #[cfg(feature = "persistence")]
    return event_record_outcome(
        record,
        projected_input.get_or_insert_with(|| {
            crate::services::automation_approval_policy::project_event(event)
        }),
    );
    #[cfg(not(feature = "persistence"))]
    {
        let _ = (index, record, event, projected_input);
        FilterOutcome::default()
    }
}

fn record_has_decision_action(index: &BehaviorIndex, record: &Value) -> bool {
    record
        .get("actionIds")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter_map(|id| index.actions.get(id))
        .any(|action| {
            action.definition.get("enabled").and_then(Value::as_bool) != Some(false)
                && action.definition.get("typeId").and_then(Value::as_str)
                    == Some(crate::decision_engine::CORE_DECISION_ACTION_TYPE)
        })
}

fn select_actions(index: &BehaviorIndex, record: &Value) -> Vec<MatchedAction> {
    let mut selected: Vec<_> = record
        .get("actionIds")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter_map(|id| index.actions.get(id))
        .filter(|r| r.definition.get("enabled").and_then(Value::as_bool) != Some(false))
        .filter_map(|r| {
            Some(MatchedAction {
                definition: r.definition.clone(),
                generation: r.generation?,
            })
        })
        .collect();
    if record.get("runMode").and_then(Value::as_str) == Some("random") && selected.len() > 1 {
        let (decisions, mut executable): (Vec<_>, Vec<_>) =
            selected.into_iter().partition(|action| {
                action.definition.get("typeId").and_then(Value::as_str)
                    == Some(crate::decision_engine::CORE_DECISION_ACTION_TYPE)
            });
        if executable.len() > 1 {
            let i = fastrand::usize(..executable.len());
            executable = vec![executable.swap_remove(i)];
        }
        selected = decisions;
        selected.extend(executable);
    }
    selected
}
