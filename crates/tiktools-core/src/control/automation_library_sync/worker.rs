//! The I/O half: capture, publish and advance the sync base.

use super::*;

#[cfg(all(feature = "cloud-auth", feature = "persistence"))]
fn sync_storage_error(error: crate::db::DatabaseError) -> OperationError {
    match error {
        crate::db::DatabaseError::LibraryDefinitionConflict => OperationError::conflict(
            "automation library changed while syncing; review the library and retry",
        ),
        crate::db::DatabaseError::SnapshotTooLarge => OperationError {
            code: "too_large",
            message: "automation library sync state exceeds its bounded budget".into(),
            data: None,
        },
        other => OperationError::internal(other.to_string()),
    }
}

#[cfg(all(feature = "cloud-auth", feature = "persistence"))]
fn sync_worker_error() -> OperationError {
    OperationError::unavailable("automation library sync worker is unavailable")
}

#[cfg(all(feature = "cloud-auth", feature = "persistence"))]
fn encode_sync_base(base: &LibrarySyncBase) -> Result<String, OperationError> {
    serde_json::to_string(base)
        .map_err(|_| OperationError::internal("automation library sync base is unavailable"))
}

impl AppCore {
    /// Captures the complete local merge input and its write fence in one
    /// blocking SQLite read transaction. This method itself is synchronous and
    /// is only called inside `spawn_blocking` by an async sync pass.
    #[cfg(all(feature = "cloud-auth", feature = "persistence"))]
    fn capture_library_sync_state(&self) -> Result<LibrarySyncCapture, OperationError> {
        let raw = self
            .db
            .automation_library_sync_state_load_or_migrate(LIBRARY_SYNC_BASE_KEY)
            .map_err(sync_storage_error)?;
        let base = match raw {
            Some(raw) => serde_json::from_str(&raw).unwrap_or_else(|error| {
                tracing::warn!(%error, "discarding corrupt automation library sync base");
                LibrarySyncBase::default()
            }),
            None => LibrarySyncBase::default(),
        };
        let service = self
            .collaboration()
            .map_err(crate::control::commands::service_error)?;
        let (catalog, stored_revision, definitions, local_version) = self
            .db
            .automation_library_sync_snapshot()
            .map_err(sync_storage_error)?;
        let catalog_revision = stored_revision.parse::<i64>().map_err(|_| {
            OperationError::internal("automation library catalog revision is unavailable")
        })?;
        let mut local_map = record_map(&definitions.value)?;
        local_map.extend(catalog_map(&catalog)?);
        Ok(LibrarySyncCapture {
            base,
            local_version,
            catalog,
            catalog_revision,
            stored_revision,
            local_map,
            host_id: service.host_id().into(),
            host_instance_id: service.instance_id().into(),
        })
    }

    /// Advances the durable agreement base only when no local write has moved
    /// the library since the commit/capture the base describes. A fence miss is
    /// safe: the next pass recomputes from the older base rather than treating
    /// the concurrent local write as already-synced state.
    #[cfg(all(feature = "cloud-auth", feature = "persistence"))]
    async fn advance_library_sync_base(
        self: &std::sync::Arc<Self>,
        expected_library_version: i64,
        base: &LibrarySyncBase,
    ) -> Result<(), OperationError> {
        let raw = encode_sync_base(base)?;
        let core = self.clone();
        let advanced = tokio::task::spawn_blocking(move || {
            let _writer = core.automation_gate()?;
            core.db
                .automation_library_sync_state_advance(expected_library_version, &raw)
                .map_err(sync_storage_error)
        })
        .await
        .map_err(|_| sync_worker_error())??;
        if advanced {
            Ok(())
        } else {
            Err(OperationError::conflict(
                "automation library changed while syncing; review the library and retry",
            ))
        }
    }

    /// The origin attributed to local pushes. Defaults to `"agent"`; the
    /// desktop calls this with `"ui"` once at startup.
    pub fn set_sync_origin(&self, origin: &str) {
        let value = if origin == "ui" { "ui" } else { "agent" };
        let mut current = recover_mutex(&self.sync_origin, "automation sync origin");
        *current = value.to_owned();
    }

    pub fn sync_origin(&self) -> &'static str {
        let current = recover_mutex(&self.sync_origin, "automation sync origin");
        if current.as_str() == "ui" {
            "ui"
        } else {
            "agent"
        }
    }

    /// Publishes the library-change domain event with the new revision.
    #[cfg(any(all(feature = "cloud-auth", feature = "persistence"), test))]
    pub(super) fn publish_automation_library_changed(&self, revision: &str) {
        self.events
            .publish_domain(crate::events::DomainEvent::WorkflowChanged {
                kind: AUTOMATION_LIBRARY_CHANGED_EVENT.to_owned(),
                id: "library".to_owned(),
                change: revision.to_owned(),
            });
    }

    /// One sync pass: fetch the Cloud record, capture a fenced local snapshot,
    /// merge both sides against the durable base, commit local effects as one
    /// transaction, publish the merged snapshot when needed, and only then
    /// advance the agreement base while the exact local fence still holds.
    #[cfg(all(feature = "cloud-auth", feature = "persistence"))]
    pub async fn automation_library_sync_now(
        self: &std::sync::Arc<Self>,
    ) -> Result<LibrarySyncResult, OperationError> {
        let _pass = self.automation_library_sync_gate.lock().await;
        let this_is_ui = self.sync_origin() == "ui";
        let origin = self.sync_origin();
        let session = self
            .cloud
            .auth()
            .session()
            .await
            .ok_or_else(|| OperationError::unavailable("Cloud sign-in is required"))?;
        let (remote, server_token) = match session.library_get().await.map_err(cloud_error)? {
            Some((record, token)) => (Some(LibrarySyncRecord::from(record)), Some(token)),
            None => (None, None),
        };
        let cursor = session.library_head().await.map_err(cloud_error)?;
        let refused = |message: String| LibrarySyncResult {
            action: LibrarySyncAction::ApplyRemote,
            revision: server_token.clone().unwrap_or_default(),
            conflicts: 1,
            rejection: Some(message),
        };

        let remote_map = match remote.as_ref() {
            Some(record) => match remote_record_state(record) {
                Ok(state) => state,
                Err(error) => {
                    return Ok(refused(format!("{}: {}", error.code, error.message)));
                }
            },
            None => BTreeMap::new(),
        };
        for (key, value) in &remote_map {
            if is_record_key(key) {
                if let Err(error) = crate::control::owner_definition::validate_source(value) {
                    return Ok(refused(format!("{}: {}", error.code, error.message)));
                }
            }
        }

        let core = self.clone();
        let capture = tokio::task::spawn_blocking(move || core.capture_library_sync_state())
            .await
            .map_err(|_| sync_worker_error())??;

        // Nothing moved on either side since the base. Only the cursor needs
        // to catch up, and even that write is fenced on the unchanged library.
        let needs_format_migration = remote
            .as_ref()
            .is_some_and(|record| record.schema_version != 2);
        if remote.is_some()
            && !needs_format_migration
            && capture.base.local_version == Some(capture.local_version)
            && server_token == capture.base.revision
        {
            self.advance_library_sync_base(
                capture.local_version,
                &LibrarySyncBase {
                    cursor,
                    ..capture.base.clone()
                },
            )
            .await?;
            return Ok(LibrarySyncResult {
                action: LibrarySyncAction::Nothing,
                revision: capture.base.revision.clone().unwrap_or_default(),
                conflicts: 0,
                rejection: None,
            });
        }

        // With no Cloud record there is nothing to be removed from: the base is treated
        // as empty, so local records are kept and published instead of being deleted.
        let base_records = if remote.is_some() {
            capture.base.records.clone()
        } else {
            BTreeMap::new()
        };
        let base_profiles = if remote.is_some() {
            capture.base.profiles.clone()
        } else {
            BTreeMap::new()
        };
        let mut merge = merge_library(
            &base_records,
            &base_profiles,
            &capture.local_map,
            &remote_map,
            this_is_ui,
        );
        // Even a content-identical legacy document is republished once in the
        // profile-scoped v2 shape. The compare-and-set publication remains the
        // migration fence: only one host can perform that replacement.
        merge.publish |= needs_format_migration;

        // Everything is checked before the first write.
        let merged_catalog = match merged_catalog(&merge.merged) {
            Ok(merged) => merged,
            Err(error) => return Ok(refused(format!("{}: {}", error.code, error.message))),
        };
        if let Err(error) = self.db.check_automation_catalog(&merged_catalog) {
            return Ok(refused(format!("invalid_params: merged catalog: {error}")));
        }
        let record_changes: BTreeMap<String, Option<Value>> = merge
            .local_changes
            .iter()
            .filter(|(key, _)| is_record_key(key))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        let catalog_changed = merge.local_changes.keys().any(|key| is_catalog_key(key));
        let mut changes = Vec::new();
        for (key, value) in &record_changes {
            let (kind, id) = split_key(key)
                .ok_or_else(|| OperationError::internal("automation sync record key is invalid"))?;
            changes.push(crate::db::AutomationLibrarySyncChange {
                kind,
                id: id.to_owned(),
                record: value.clone(),
            });
        }

        let batch = crate::db::AutomationLibrarySyncBatch {
            fence_version: capture.local_version,
            expected_catalog_revision: capture.catalog_revision,
            catalog: catalog_changed.then_some(merged_catalog.clone()),
            changes,
        };
        let core = self.clone();
        let applied = tokio::task::spawn_blocking(move || {
            let _writer = core.automation_gate()?;
            let applied = core
                .db
                .apply_automation_library_sync_batch(batch)
                .map_err(sync_storage_error)?;
            if applied.changed {
                core.refresh_automation_snapshot_locked()?;
            }
            Ok::<_, OperationError>(applied)
        })
        .await
        .map_err(|_| sync_worker_error())??;

        let mut revision = server_token.clone().unwrap_or_default();
        let mut token_after = server_token.clone();
        if merge.publish {
            // Do not publish a snapshot computed from a fence that a local
            // write has already invalidated. The race that remains after this
            // check is recoverable because the base below cannot advance past
            // that write.
            let core = self.clone();
            let expected = applied.local_version;
            let current = tokio::task::spawn_blocking(move || {
                core.db
                    .automation_library_version()
                    .map_err(sync_storage_error)
            })
            .await
            .map_err(|_| sync_worker_error())??;
            if current != expected {
                return Err(OperationError::conflict(
                    "automation library changed while syncing; review the library and retry",
                ));
            }
            let snapshot = published_snapshot(
                &capture.host_id,
                &capture.host_instance_id,
                &capture.stored_revision,
                &merged_catalog,
                &merge.merged,
                publication_migration(remote.as_ref(), server_token.as_deref(), &capture.host_id),
            );
            let record = cloud_client::LibraryRecord {
                schema_version: 2,
                origin: origin.to_owned(),
                revision: applied.local_version.to_string(),
                snapshot,
                updated_at: None,
            };
            let token = session
                .library_put(&record, server_token.as_deref())
                .await
                .map_err(cloud_error)?;
            revision = token.clone();
            token_after = Some(token);
        }

        // The base is only a lagging agreement cache. If publication failed,
        // this point is never reached; if its outcome was uncertain, the next
        // pass converges because this base was not advanced. If a local write
        // intervened, the conditional write refuses to include it in the base.
        self.advance_library_sync_base(
            applied.local_version,
            &LibrarySyncBase {
                local_version: Some(applied.local_version),
                revision: token_after,
                cursor,
                records: merge
                    .merged
                    .iter()
                    .map(|(key, value)| (key.clone(), owner_library_digest(value)))
                    .collect(),
                profiles: merge
                    .merged
                    .iter()
                    .filter(|(key, _)| key.starts_with("profile:"))
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect(),
            },
        )
        .await?;

        let changed = !merge.local_changes.is_empty() || merge.publish;
        let action = if merge.conflicts > 0 {
            if this_is_ui {
                LibrarySyncAction::PushLocalWinsConflict
            } else {
                LibrarySyncAction::ApplyRemoteWinsConflict
            }
        } else if !merge.local_changes.is_empty() {
            LibrarySyncAction::ApplyRemote
        } else if merge.publish {
            LibrarySyncAction::PushLocal
        } else {
            LibrarySyncAction::Nothing
        };
        if changed {
            self.publish_automation_library_changed(&revision);
        }
        Ok(LibrarySyncResult {
            action,
            revision,
            conflicts: merge.conflicts,
            rejection: None,
        })
    }

    /// Replaces a Cloud library record that cannot be read with this device's
    /// fenced local snapshot. Local writes during the network operation prevent
    /// the base from advancing, so they are never mistaken for synced content.
    #[cfg(all(feature = "cloud-auth", feature = "persistence"))]
    pub async fn automation_library_sync_replace_unreadable(
        self: &std::sync::Arc<Self>,
    ) -> Result<LibrarySyncResult, OperationError> {
        let _pass = self.automation_library_sync_gate.lock().await;
        let origin = self.sync_origin();
        let session = self
            .cloud
            .auth()
            .session()
            .await
            .ok_or_else(|| OperationError::unavailable("Cloud sign-in is required"))?;
        let (remote, server_token) = match session.library_get().await.map_err(cloud_error)? {
            Some((record, token)) => (Some(LibrarySyncRecord::from(record)), Some(token)),
            None => (None, None),
        };
        let cursor = session.library_head().await.map_err(cloud_error)?;
        if let Some(record) = remote.as_ref() {
            if remote_record_state(record).is_ok() {
                return Err(OperationError::invalid(
                    "the Cloud library record is readable; use automation.library.sync.now",
                ));
            }
        }
        let core = self.clone();
        let capture = tokio::task::spawn_blocking(move || core.capture_library_sync_state())
            .await
            .map_err(|_| sync_worker_error())??;
        let snapshot = published_snapshot(
            &capture.host_id,
            &capture.host_instance_id,
            &capture.stored_revision,
            &capture.catalog,
            &capture.local_map,
            None,
        );
        let core = self.clone();
        let expected = capture.local_version;
        let current = tokio::task::spawn_blocking(move || {
            core.db
                .automation_library_version()
                .map_err(sync_storage_error)
        })
        .await
        .map_err(|_| sync_worker_error())??;
        if current != expected {
            return Err(OperationError::conflict(
                "automation library changed while syncing; review the library and retry",
            ));
        }
        let record = cloud_client::LibraryRecord {
            schema_version: 2,
            origin: origin.to_owned(),
            revision: capture.local_version.to_string(),
            snapshot,
            updated_at: None,
        };
        let token = session
            .library_put(&record, server_token.as_deref())
            .await
            .map_err(cloud_error)?;
        self.advance_library_sync_base(
            capture.local_version,
            &LibrarySyncBase {
                local_version: Some(capture.local_version),
                revision: Some(token.clone()),
                cursor,
                records: capture
                    .local_map
                    .iter()
                    .map(|(key, value)| (key.clone(), owner_library_digest(value)))
                    .collect(),
                profiles: capture
                    .local_map
                    .iter()
                    .filter(|(key, _)| key.starts_with("profile:"))
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect(),
            },
        )
        .await?;
        self.publish_automation_library_changed(&token);
        Ok(LibrarySyncResult {
            action: LibrarySyncAction::PushLocal,
            revision: token,
            conflicts: 0,
            rejection: None,
        })
    }

    /// Offline builds keep the same call shape but cannot sync.
    #[cfg(not(all(feature = "cloud-auth", feature = "persistence")))]
    pub async fn automation_library_sync_now(&self) -> Result<LibrarySyncResult, OperationError> {
        Err(OperationError::capability_unavailable(
            "automation library sync requires cloud-auth",
        ))
    }

    /// Offline builds keep the same call shape but cannot replace Cloud state.
    #[cfg(not(all(feature = "cloud-auth", feature = "persistence")))]
    pub async fn automation_library_sync_replace_unreadable(
        &self,
    ) -> Result<LibrarySyncResult, OperationError> {
        Err(OperationError::capability_unavailable(
            "automation library sync requires cloud-auth",
        ))
    }
}
