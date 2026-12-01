//! Closed status projections. Arbitrary behavior payload JSON never leaves the
//! owner through these reads, and is never even materialized to build them.
use super::{
    json, params, provenance, review, versions, DatabaseError, DatabaseManager, Value, Versioned,
};
use crate::collaboration::{
    AutomationFamily, AutomationSummary, Grant, ResourceKind, ResourceVersion,
};

fn table(family: AutomationFamily) -> &'static str {
    match family {
        AutomationFamily::Action => "behavior_actions",
        AutomationFamily::Event => "behavior_events",
    }
}
fn source_grant_allows(grant: &Grant, family: AutomationFamily, id: &str) -> bool {
    use crate::collaboration::Capability;
    grant.validate().is_ok()
        && grant.capabilities.contains(&Capability::AutomationRead)
        && grant.capabilities.contains(&Capability::AutomationEdit)
        && !grant.resources.contains_key(&ResourceKind::Live)
        && grant.allows_automation(family, id)
        && grant.automation_delegation.as_ref().is_some_and(|p| {
            (p.allow_owner_source && p.allow_owner_edits)
                || (p.allow_other_author_source && p.allow_other_author_edits)
        })
}

fn source_authority_allows(
    authority: &provenance::BehaviorAuthority,
    principal: &str,
    grant: &Grant,
) -> bool {
    let policy = grant.automation_delegation.as_ref();
    match authority {
        provenance::BehaviorAuthority::Owner => {
            policy.is_some_and(|p| p.allow_owner_source && p.allow_owner_edits)
        }
        provenance::BehaviorAuthority::Delegated { principal_id, .. } => {
            principal_id == principal
                || policy.is_some_and(|p| p.allow_other_author_source && p.allow_other_author_edits)
        }
    }
}
fn select(family: AutomationFamily) -> String {
    format!(
        "SELECT CASE WHEN length(CAST(b.id AS BLOB))<=128 THEN b.id ELSE NULL END,
        substr(b.name,1,160),b.enabled,v.revision FROM {} b JOIN control_resource_versions v
        ON v.kind='automation' AND v.scope=?1 AND v.resource_id=b.id AND v.deleted=0",
        table(family)
    )
}
fn summary(
    row: &rusqlite::Row<'_>,
    family: AutomationFamily,
) -> Result<(Value, ResourceVersion), DatabaseError> {
    let id: Option<String> = row.get(0)?;
    let id = id.ok_or(DatabaseError::SnapshotTooLarge)?;
    let revision: i64 = row.get(3)?;
    if revision <= 0
        || id.trim() != id
        || id.is_empty()
        || id.contains('*')
        || id.chars().any(char::is_control)
    {
        return Err(DatabaseError::Invalid(
            "invalid automation projection identity".into(),
        ));
    }
    let value = AutomationSummary {
        kind: family,
        id: id.clone(),
        name: row.get(1)?,
        enabled: row.get(2)?,
        definition_redacted: true,
    };
    Ok((
        serde_json::to_value(value)?,
        ResourceVersion {
            kind: ResourceKind::Automation,
            scope: family.scope().into(),
            id,
            revision: revision.to_string(),
        },
    ))
}
fn append(
    records: &mut Vec<(Value, ResourceVersion)>,
    used: &mut usize,
    row: (Value, ResourceVersion),
    page: usize,
    total: usize,
) -> Result<(), DatabaseError> {
    let bytes = serde_json::to_vec(&row.0)?.len() + serde_json::to_vec(&row.1)?.len() + 2;
    *used = used
        .checked_add(bytes)
        .ok_or(DatabaseError::SnapshotTooLarge)?;
    if bytes > page || *used > total.min(crate::collaboration::SNAPSHOT_BYTES) {
        return Err(DatabaseError::SnapshotTooLarge);
    }
    records.push(row);
    Ok(())
}

impl DatabaseManager {
    pub(crate) fn load_behavior_summaries(
        &self,
        grant: &Grant,
        family: Option<AutomationFamily>,
        page: usize,
        total: usize,
    ) -> Result<Vec<(Value, ResourceVersion)>, DatabaseError> {
        grant
            .validate()
            .map_err(|_| DatabaseError::Invalid("invalid automation grant".into()))?;
        let mut db = self.open(&self.automation_path())?;
        let tx = db.transaction()?;
        let mut records = Vec::new();
        let mut used = 0;
        for kind in [AutomationFamily::Event, AutomationFamily::Action] {
            if family.is_some_and(|f| f != kind) {
                continue;
            }
            if let Some(ids) = grant.resources.get(&ResourceKind::Automation) {
                // Restricted reads perform indexed lookups only. Never load a
                // hidden record's label/payload while filtering the full table.
                let mut stmt = tx.prepare(&format!("{} WHERE b.id=?2", select(kind)))?;
                for qualified in ids {
                    let Some((scope, id)) = qualified.split_once(':') else {
                        continue;
                    };
                    if scope != kind.scope() || !grant.allows_automation(kind, id) {
                        continue;
                    }
                    let mut rows = stmt.query(params![kind.scope(), id])?;
                    if let Some(row) = rows.next()? {
                        append(&mut records, &mut used, summary(row, kind)?, page, total)?;
                    }
                }
            } else {
                let mut stmt = tx.prepare(&format!("{} ORDER BY b.id", select(kind)))?;
                let mut rows = stmt.query([kind.scope()])?;
                while let Some(row) = rows.next()? {
                    append(&mut records, &mut used, summary(row, kind)?, page, total)?;
                }
            }
        }
        tx.commit()?;
        Ok(records)
    }
    pub(crate) fn behavior_summary(
        &self,
        family: AutomationFamily,
        id: &str,
        bytes: usize,
    ) -> Result<Versioned<Option<Value>>, DatabaseError> {
        let mut db = self.open(&self.automation_path())?;
        let tx = db.transaction()?;
        let result = {
            let mut stmt = tx.prepare(&format!("{} WHERE b.id=?2", select(family)))?;
            let mut rows = stmt.query(params![family.scope(), id])?;
            match rows.next()? {
                Some(row) => {
                    let (value, version) = summary(row, family)?;
                    Versioned::new(Some(value), vec![version])
                }
                None => Versioned::new(
                    None,
                    vec![versions::version(
                        table(family),
                        id,
                        versions::current(&tx, table(family), id)?,
                    )?],
                ),
            }
        };
        if serde_json::to_vec(&result)?.len() > bytes {
            return Err(DatabaseError::SnapshotTooLarge);
        }
        tx.commit()?;
        Ok(result)
    }
}

impl DatabaseManager {
    /// Explicitly shared source for a scoped definition. Foreign authors and
    /// the Owner require their respective sharing grant; dependencies stay private.
    pub(crate) fn behavior_shared_source(
        &self,
        family: AutomationFamily,
        id: &str,
        auth: &crate::collaboration::Authorization,
        budget: usize,
    ) -> Result<Versioned<Value>, DatabaseError> {
        let denied = || DatabaseError::CommandAuthorization(crate::collaboration::Error::Forbidden);
        let identity = auth
            .snapshot()
            .map_err(DatabaseError::CommandAuthorization)?;
        if !source_grant_allows(&identity.grant, family, id) {
            return Err(denied());
        }
        let table = table(family);
        let mut db = self.open(&self.automation_path())?;
        let tx = db.transaction()?;
        let provenance = provenance::get(&tx, table, id)?.ok_or_else(denied)?;
        if !source_authority_allows(
            &provenance.authority,
            &identity.principal_id,
            &identity.grant,
        ) {
            return Err(denied());
        }
        let (record, _, version) = review::record(&tx, table, id, &mut 0)?;
        let record = record.ok_or_else(denied)?;
        let value =
            json!({"kind":family.scope(),"id":id,"revision":version.revision,"record":record});
        if serde_json::to_vec(&value)?.len() > budget {
            return Err(DatabaseError::SnapshotTooLarge);
        }
        let latest = auth
            .snapshot()
            .map_err(DatabaseError::CommandAuthorization)?;
        if latest.principal_id != identity.principal_id
            || latest.session_id != identity.session_id
            || latest.grant_revision != identity.grant_revision
            || latest.grant != identity.grant
        {
            return Err(denied());
        }
        tx.commit()?;
        Ok(Versioned::new(value, vec![version]))
    }

    /// Revalidate a previously read source without loading its payload.
    pub(crate) fn behavior_shared_source_current(
        &self,
        family: AutomationFamily,
        id: &str,
        revision: &str,
        auth: &crate::collaboration::Authorization,
    ) -> Result<bool, DatabaseError> {
        let Some(revision) = revision
            .parse::<i64>()
            .ok()
            .filter(|n| *n > 0 && n.to_string() == revision)
        else {
            return Ok(false);
        };
        let identity = auth
            .snapshot()
            .map_err(DatabaseError::CommandAuthorization)?;
        if !source_grant_allows(&identity.grant, family, id) {
            return Ok(false);
        }
        let table = table(family);
        let mut db = self.open(&self.automation_path())?;
        let tx = db.transaction()?;
        let live: bool = tx.query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM {table} b JOIN control_resource_versions v ON v.kind='automation' AND v.scope=?1 AND v.resource_id=b.id AND v.deleted=0 WHERE b.id=?2 AND v.revision=?3)"),
            params![family.scope(), id, revision], |row| row.get(0),
        )?;
        let allowed = live
            && provenance::get(&tx, table, id)?.is_some_and(|p| {
                source_authority_allows(&p.authority, &identity.principal_id, &identity.grant)
            });
        let latest = auth
            .snapshot()
            .map_err(DatabaseError::CommandAuthorization)?;
        let unchanged = latest.principal_id == identity.principal_id
            && latest.session_id == identity.session_id
            && latest.grant_revision == identity.grant_revision
            && latest.grant == identity.grant;
        tx.commit()?;
        Ok(allowed && unchanged)
    }
}
