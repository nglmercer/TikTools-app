//! Offline selection staging, explicit conflict resolution and record validation.
use super::{BTreeMap, Edit, Pending, Record, SyncError, SyncState, COLLECTION};

impl SyncState {
    pub fn new(origin: String, account_id: String) -> Self {
        Self {
            origin,
            account_id,
            cursor: 0,
            entries: BTreeMap::new(),
        }
    }

    /// Stage an edit locally. Repeated local changes retain the original base revision.
    pub fn stage(&mut self, key: String, edit: Edit) -> Result<(), SyncError> {
        if !valid_key(&key)
            || matches!(&edit, Edit::Put(value) if value.schema_version != 1 || value.plugin_id != key || value.version.len() > 64 || semver::Version::parse(&value.version).is_err())
        {
            return Err(SyncError::Configuration);
        }
        let entry = self.entries.entry(key).or_default();
        if let Some(pending) = &mut entry.pending {
            pending.edit = edit;
        } else {
            entry.pending = Some(Pending {
                base_revision: entry.remote.as_ref().map(|r| r.revision),
                edit,
                conflict: false,
            });
        }
        Ok(())
    }

    /// Explicit user choice to keep local data after reviewing a conflict.
    pub fn rebase(&mut self, key: &str) -> Result<(), SyncError> {
        let entry = self.entries.get_mut(key).ok_or(SyncError::NoPendingEdit)?;
        let pending = entry.pending.as_mut().ok_or(SyncError::NoPendingEdit)?;
        pending.base_revision = entry.remote.as_ref().map(|r| r.revision);
        pending.conflict = false;
        Ok(())
    }

    /// Explicit user choice to discard an unsent local edit.
    pub fn discard(&mut self, key: &str) -> Result<(), SyncError> {
        let entry = self.entries.get_mut(key).ok_or(SyncError::NoPendingEdit)?;
        if entry.pending.take().is_none() {
            return Err(SyncError::NoPendingEdit);
        }
        Ok(())
    }

    pub(super) fn apply(&mut self, record: Record) -> Result<(), SyncError> {
        validate_record(&record)?;
        let entry = self.entries.entry(record.key.clone()).or_default();
        if entry
            .remote
            .as_ref()
            .is_some_and(|old| old.revision >= record.revision)
        {
            return Ok(());
        }
        match entry.pending.take() {
            // Both sides already reached the same state: nothing to send or review.
            Some(pending) if matches_edit(&record, &pending.edit) => {}
            Some(mut pending) => {
                if pending.base_revision != Some(record.revision) {
                    pending.conflict = true;
                }
                entry.pending = Some(pending);
            }
            None => {}
        }
        entry.remote = Some(record);
        Ok(())
    }
}

/// Whether a server record already holds exactly the value of a pending edit.
pub(super) fn matches_edit(record: &Record, edit: &Edit) -> bool {
    match edit {
        Edit::Put(value) => !record.deleted && record.value.as_ref() == Some(value),
        Edit::Delete => record.deleted,
    }
}

/// Selection keys are plugin ids, so this mirrors
/// `tiktools_plugin_api::manifest::is_valid_plugin_id`: first-party plugins
/// use bare ids (`tts`, `vad`) as often as dotted ones (`sonicboom.server`),
/// and requiring a dot silently dropped every bare-id selection.
pub(super) fn valid_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    (2..=128).contains(&bytes.len())
        && bytes[0].is_ascii_lowercase()
        && bytes[1..].iter().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-')
        })
}

pub(super) fn validate_record(record: &Record) -> Result<(), SyncError> {
    if record.collection != COLLECTION
        || !valid_key(&record.key)
        || record.revision <= 0
        || record.deleted != record.value.is_none()
        || record.value.as_ref().is_some_and(|v| {
            v.schema_version != 1
                || v.plugin_id != record.key
                || v.version.len() > 64
                || semver::Version::parse(&v.version).is_err()
        })
    {
        return Err(SyncError::Protocol);
    }
    Ok(())
}
