//! Headless Cloud account operations. Everything crossing this boundary
//! is nonsecret ([`AccountStatus`]); tokens stay in native code.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::OperationError;
use crate::{
    cloud_account::{AuthError, CloudLoginBegin},
    AppCore,
};
#[cfg(feature = "cloud-sync")]
use crate::events::{DomainEvent, EventBus};

/// Best-effort, nonsecret invalidation for other clients of this AppCore.
/// This is not an acknowledgment or a cross-process authorization fence.
#[cfg(feature = "cloud-sync")]
pub(super) struct CloudContextInvalidation<'a>(&'a EventBus);

#[cfg(feature = "cloud-sync")]
impl<'a> CloudContextInvalidation<'a> {
    pub(super) fn new(events: &'a EventBus) -> Self {
        events.publish_presentation_domain(DomainEvent::CloudContextInvalidated {});
        Self(events)
    }
}

#[cfg(feature = "cloud-sync")]
impl Drop for CloudContextInvalidation<'_> {
    fn drop(&mut self) {
        self.0
            .publish_presentation_domain(DomainEvent::CloudContextInvalidated {});
    }
}

#[cfg(all(test, feature = "cloud-sync"))]
mod invalidation_tests {
    use super::*;
    use std::sync::Arc;

    #[tokio::test]
    async fn context_invalidation_is_nonsecret_and_brackets_the_transition() {
        let events = EventBus::new(4);
        let mut owner = events.subscribe_projection();
        let mut plugin = events.subscribe_plugin_domain();
        let guard = CloudContextInvalidation::new(&events);
        let first = owner.recv().await.unwrap();
        assert_eq!(first.topic(), "cloud.context.invalidated");
        assert_eq!(first.to_envelope().unwrap().data, serde_json::json!({}));
        assert!(!first.is_lossy());
        drop(guard);
        assert_eq!(owner.recv().await.unwrap().topic(), first.topic());
        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(30), plugin.recv_shared())
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn real_account_and_consent_operations_notify_owner_without_secrets() {
        struct Emitter;
        impl crate::HostEmitter for Emitter {
            fn emit(&self, _: crate::HostMessage) {}
        }
        let root = std::env::temp_dir().join(format!(
            "cloud-context-events-{}-{}",
            std::process::id(),
            fastrand::u64(..)
        ));
        let paths = crate::paths::AppPaths {
            data: root.join("data"),
            plugins: root.join("plugins"),
            plugin_data: root.join("plugin-data"),
            builtin_plugins: root.join("no-builtins"),
            development_plugins: None,
            logs: root.join("logs"),
            temp: root.join("temp"),
            root: root.clone(),
        };
        let core = Arc::new(AppCore::with_paths(
            Arc::new(Emitter),
            Arc::new(crate::NoopMediaHost),
            paths,
        ));
        let mut owner = core.events.subscribe_projection();
        core.sync_set_enabled(false).unwrap();
        for _ in 0..2 {
            let event = owner.recv().await.unwrap();
            assert_eq!(event.topic(), "cloud.context.invalidated");
            assert_eq!(event.to_envelope().unwrap().data, serde_json::json!({}));
        }
        core.cloud_logout().await.unwrap();
        for _ in 0..2 {
            let event = owner.recv().await.unwrap();
            assert_eq!(event.topic(), "cloud.context.invalidated");
            assert_eq!(event.to_envelope().unwrap().data, serde_json::json!({}));
        }
        core.sync_set_enabled(true).unwrap();
        for _ in 0..2 {
            assert_eq!(
                owner.recv().await.unwrap().topic(),
                "cloud.context.invalidated"
            );
        }
        // sync_now has no active account, so the coordinator itself attempts
        // restore. That indirect path must notify the same owner listeners.
        assert!(core.sync_now().await.is_err());
        for _ in 0..2 {
            assert_eq!(
                owner.recv().await.unwrap().topic(),
                "cloud.context.invalidated"
            );
        }
        core.shutdown().await;
        let _ = std::fs::remove_dir_all(root);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CloudLoginUrl {
    pub browser_url: String,
}

impl From<CloudLoginBegin> for CloudLoginUrl {
    fn from(begin: CloudLoginBegin) -> Self {
        Self {
            browser_url: begin.browser_url,
        }
    }
}

fn auth_error(error: AuthError) -> OperationError {
    let reason = error.code();
    let message = error.to_string();
    let data = serde_json::json!({ "reason": reason });
    let mut operation = match &error {
        AuthError::Unconfigured | AuthError::NoSavedSession | AuthError::StorageUnavailable => {
            OperationError::unavailable(message)
        }
        AuthError::AlreadyInProgress
        | AuthError::NoLoginInProgress
        | AuthError::AlreadySignedIn => OperationError::conflict(message),
        AuthError::Cancelled | AuthError::Expired | AuthError::Failed(_) => {
            OperationError::internal(message)
        }
    };
    operation.data = Some(data);
    operation
}

impl AppCore {
    fn cloud(&self) -> &crate::cloud_account::CloudAccount {
        &self.cloud
    }

    /// Cloud auth broker for host-mediated host calls (never exposed to plugins).
    #[cfg(feature = "cloud-auth")]
    pub fn cloud_auth(&self) -> &tiktools_cloud_auth::CloudAuth {
        self.cloud.auth()
    }

    /// Cloud Teams API used by the host to mint relay tickets for the
    /// installable remote-control plugin. The plugin never gets a session.
    #[cfg(all(feature = "cloud-auth", feature = "http"))]
    pub fn teams_api(&self) -> &crate::cloud_teams::CloudTeams {
        &self.teams
    }

    /// The signed-in account's plan, ceilings and current usage. Needs a session.
    pub async fn cloud_plan(&self) -> Result<AccountPlanView, OperationError> {
        let session = self
            .cloud()
            .auth()
            .session()
            .await
            .ok_or_else(|| OperationError::unavailable("Cloud sign-in is required"))?;
        let plan = session
            .plan()
            .await
            .map_err(|error| OperationError::unavailable(error.to_string()))?;
        Ok(AccountPlanView::from(plan))
    }

    async fn cloud_session(&self) -> Result<std::sync::Arc<cloud_client::Session>, OperationError> {
        self.cloud()
            .auth()
            .session()
            .await
            .ok_or_else(|| OperationError::unavailable("Cloud sign-in is required"))
    }

    /// Portable, versioned copy of every Cloud-owned domain for this account.
    pub async fn cloud_backup(&self) -> Result<Value, OperationError> {
        self.cloud_session()
            .await?
            .backup()
            .await
            .map_err(|error| OperationError::unavailable(error.to_string()))
    }

    /// Summarize what a restore would import without changing anything.
    pub async fn cloud_backup_preview(&self, manifest: Value) -> Result<Value, OperationError> {
        self.cloud_session()
            .await?
            .restore(&manifest, "replace", true)
            .await
            .map_err(|error| OperationError::unavailable(error.to_string()))
    }

    /// Apply the manifest on this device. An explicit, guarded operation.
    pub async fn cloud_backup_restore(&self, manifest: Value) -> Result<Value, OperationError> {
        self.cloud_session()
            .await?
            .restore(&manifest, "replace", false)
            .await
            .map_err(|error| OperationError::unavailable(error.to_string()))
    }

    pub async fn cloud_backup_list(&self) -> Result<Vec<StoredBackupView>, OperationError> {
        let items = self
            .cloud_session()
            .await?
            .backup_list()
            .await
            .map_err(|error| OperationError::unavailable(error.to_string()))?;
        Ok(items.into_iter().map(Into::into).collect())
    }

    pub async fn cloud_backup_create_named(
        &self,
        name: String,
        manifest: Option<Value>,
    ) -> Result<StoredBackupView, OperationError> {
        let item = self
            .cloud_session()
            .await?
            .backup_create_named(&name, manifest.as_ref())
            .await
            .map_err(|error| OperationError::unavailable(error.to_string()))?;
        Ok(item.into())
    }

    pub async fn cloud_backup_get(&self, id: String) -> Result<Value, OperationError> {
        self.cloud_session()
            .await?
            .backup_get(&id)
            .await
            .map_err(|error| OperationError::unavailable(error.to_string()))
    }

    pub async fn cloud_backup_delete(&self, id: String) -> Result<Value, OperationError> {
        self.cloud_session()
            .await?
            .backup_delete(&id)
            .await
            .map_err(|error| OperationError::unavailable(error.to_string()))
    }

    pub async fn cloud_backup_restore_stored(
        &self,
        id: String,
        mode: String,
        dry_run: bool,
    ) -> Result<Value, OperationError> {
        self.cloud_session()
            .await?
            .backup_restore_stored(&id, &mode, dry_run)
            .await
            .map_err(|error| OperationError::unavailable(error.to_string()))
    }

    pub async fn cloud_status(&self) -> Result<tiktools_cloud_auth::AccountStatus, OperationError> {
        Ok(self.cloud().auth().status().await)
    }

    pub async fn cloud_begin_login(&self) -> Result<CloudLoginUrl, OperationError> {
        self.cloud_begin_login_for(None).await
    }

    pub async fn cloud_reserve_login(&self) -> Result<String, OperationError> {
        self.cloud()
            .auth()
            .reserve_login()
            .await
            .map_err(auth_error)
    }

    pub async fn cloud_start_login_code(
        &self,
        operation: Option<&str>,
        email: &str,
    ) -> Result<tiktools_cloud_auth::LoginCodeStatus, OperationError> {
        self.cloud()
            .auth()
            .start_login_code(operation, email)
            .await
            .map_err(auth_error)
    }

    pub async fn cloud_relay_login_code(
        &self,
        operation: Option<&str>,
    ) -> Result<tiktools_cloud_auth::LoginCodeStatus, OperationError> {
        self.cloud()
            .auth()
            .relay_login_code(operation)
            .await
            .map_err(auth_error)
    }

    pub async fn cloud_redeem_login_code(
        &self,
        operation: Option<&str>,
        code: &str,
    ) -> Result<tiktools_cloud_auth::AccountStatus, OperationError> {
        self.cloud()
            .auth()
            .redeem_login_code(operation, code)
            .await
            .map_err(auth_error)
    }

    pub async fn cloud_begin_login_for(
        &self,
        operation: Option<&str>,
    ) -> Result<CloudLoginUrl, OperationError> {
        self.cloud()
            .auth()
            .begin_login_for(operation)
            .await
            .map(|begin| CloudLoginUrl {
                browser_url: begin.browser_url,
            })
            .map_err(auth_error)
    }

    pub async fn cloud_open_browser(&self) -> Result<(), OperationError> {
        self.cloud_open_browser_for(None).await
    }

    pub async fn cloud_open_browser_for(
        &self,
        operation: Option<&str>,
    ) -> Result<(), OperationError> {
        self.cloud()
            .auth()
            .open_browser_for(operation)
            .await
            .map_err(auth_error)
    }

    pub async fn cloud_complete_login(
        &self,
    ) -> Result<tiktools_cloud_auth::AccountStatus, OperationError> {
        self.cloud_complete_login_for(None).await
    }

    pub async fn cloud_complete_login_for(
        &self,
        operation: Option<&str>,
    ) -> Result<tiktools_cloud_auth::AccountStatus, OperationError> {
        self.cloud()
            .auth()
            .complete_login_for(operation)
            .await
            .map_err(auth_error)
    }

    pub async fn cloud_cancel_login(
        &self,
    ) -> Result<tiktools_cloud_auth::AccountStatus, OperationError> {
        self.cloud_cancel_login_for(None).await
    }

    pub async fn cloud_cancel_login_for(
        &self,
        operation: Option<&str>,
    ) -> Result<tiktools_cloud_auth::AccountStatus, OperationError> {
        self.cloud()
            .auth()
            .cancel_login_for(operation)
            .await
            .map_err(auth_error)
    }

    pub async fn cloud_restore(
        &self,
    ) -> Result<tiktools_cloud_auth::AccountStatus, OperationError> {
        self.cloud().auth().restore().await.map_err(auth_error)
    }

    pub async fn cloud_logout(&self) -> Result<tiktools_cloud_auth::AccountStatus, OperationError> {
        let result = self.cloud().auth().logout().await.map_err(auth_error);
        let service = self
            .collaboration
            .lock()
            .map_err(|_| OperationError::internal("collaboration lock unavailable"))?
            .clone();
        if let Some(service) = service {
            service
                .retain_cloud_peer_source(None)
                .map_err(|error| OperationError {
                    code: error.code(),
                    message: error.to_string(),
                    data: None,
                })?;
        }
        result
    }
}

/// Plan ceilings of the signed-in account (nonsecret).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlanLimitsView {
    pub max_records: i64,
    pub max_bytes: i64,
    pub max_assets: i64,
    pub max_assets_bytes: i64,
    pub max_overlays: i64,
    pub max_overlay_bytes: i64,
    pub max_backups: i64,
    pub max_backup_bytes: i64,
}

/// Current storage usage of the signed-in account (nonsecret).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlanUsageView {
    pub records: i64,
    pub record_bytes: i64,
    pub assets: i64,
    pub asset_bytes: i64,
    pub overlays: i64,
    pub overlay_bytes: i64,
    pub backups: i64,
    pub backup_bytes: i64,
}

/// The plan, its ceilings and the current usage (nonsecret).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AccountPlanView {
    pub plan: String,
    pub limits: PlanLimitsView,
    pub usage: PlanUsageView,
}

impl From<cloud_client::AccountPlan> for AccountPlanView {
    fn from(plan: cloud_client::AccountPlan) -> Self {
        Self {
            plan: plan.plan,
            limits: PlanLimitsView {
                max_records: plan.limits.max_records,
                max_bytes: plan.limits.max_bytes,
                max_assets: plan.limits.max_assets,
                max_assets_bytes: plan.limits.max_assets_bytes,
                max_overlays: plan.limits.max_overlays,
                max_overlay_bytes: plan.limits.max_overlay_bytes,
                max_backups: plan.limits.max_backups,
                max_backup_bytes: plan.limits.max_backup_bytes,
            },
            usage: PlanUsageView {
                records: plan.usage.records,
                record_bytes: plan.usage.record_bytes,
                assets: plan.usage.assets,
                asset_bytes: plan.usage.asset_bytes,
                overlays: plan.usage.overlays,
                overlay_bytes: plan.usage.overlay_bytes,
                backups: plan.usage.backups,
                backup_bytes: plan.usage.backup_bytes,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct StoredBackupView {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub size_bytes: i64,
    pub workspace_sync: usize,
    pub library: usize,
    pub media_library: usize,
    pub assets: usize,
}

impl From<cloud_client::StoredBackup> for StoredBackupView {
    fn from(value: cloud_client::StoredBackup) -> Self {
        Self {
            id: value.id,
            name: value.name,
            created_at: value.created_at,
            size_bytes: value.size_bytes,
            workspace_sync: value.workspace_sync,
            library: value.library,
            media_library: value.media_library,
            assets: value.assets,
        }
    }
}
