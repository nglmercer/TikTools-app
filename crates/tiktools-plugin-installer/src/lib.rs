mod error;
mod installer;
mod jobs;
mod layout;
mod locks;
mod native_libs;
mod preview;
mod receipt;
mod sfc;
mod sources;
mod spec;
mod styles;
mod updates;

#[cfg(test)]
mod tests;

pub use error::{InstallError, InstallErrorCode};
pub use installer::{
    ActivationHooks, CommitOptions, Consent, InstallOutcome, InstalledPackageEvidence,
    InstalledVersions, Installer, InstallerConfig, LockedPackageStore, NoopHooks, PreparedPackage,
    SignaturePolicy, DEFAULT_RETAINED_VERSIONS,
};
pub use jobs::{
    JobHandle, JobKind, JobListener, JobProgress, JobRegistry, JobReporter, JobSnapshot, JobStage,
    JobStatus, NoopReporter,
};
pub use layout::{StoreLayout, STAGING_DIRECTORY};
pub use preview::{ChangeKind, PackagePreview, PermissionDiff, SecurityModel};
pub use receipt::{
    CloudArtifactIdentity, InstallReceipt, PackageOrigin, ReceiptStore, RetainedVersion,
    SignatureState, SignatureStatus, UpdatePolicy,
};
pub use sfc::{compile_installed_plugin_sfcs, compile_plugin_sfcs_into};
pub use sources::{ExpectedRelease, PackageSources, ResolvedSource};
pub use spec::{PackageSpec, PackageSpecInput};
pub use styles::{compile_installed_plugin_styles, compile_plugin_styles_into};
pub use updates::{check_updates, update_for_document, UpdateInfo, UpdateKind, UpdateReport};
