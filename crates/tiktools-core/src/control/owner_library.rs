//! Native atomic automation-library transitions. Source is confined to an
//! explicit snapshot/submission; recovery retains only original-result metadata.
use super::{AutomationKind, OperationError};
use crate::collaboration::{CommandReceipt, ResourceVersion};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const OWNER_LIBRARY_MAX_BYTES: usize = 8 * 1024 * 1024;
pub const OWNER_LIBRARY_MAX_CATALOG_BYTES: usize = 4 * 1024 * 1024;
pub const OWNER_LIBRARY_MAX_RECORDS: usize = 512;
#[cfg(feature = "persistence")]
pub(crate) const LIBRARY_STATE_KEYS: [&str; 3] = [
    "behavior.profiles.packs",
    "behavior.profiles.active",
    "behavior.templates.custom",
];

mod runtime;
#[cfg(all(test, feature = "persistence"))]
pub(crate) use runtime::pause_owner_library_worker;
#[cfg(feature = "persistence")]
pub(crate) use runtime::{library_now, library_rejection};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibraryProfile {
    pub id: String,
    pub name: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibraryPack {
    pub id: String,
    pub name: String,
    pub description: String,
    pub event_ids: Vec<String>,
    pub action_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibraryCatalog {
    pub packs: Vec<OwnerLibraryPack>,
    pub active_id: String,
    pub templates: Vec<Value>,
}
impl Default for OwnerLibraryCatalog {
    fn default() -> Self {
        Self {
            packs: Vec::new(),
            active_id: "default".into(),
            templates: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibraryEntry {
    pub actions: Vec<Value>,
    pub event: Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum OwnerLibraryOperation {
    CreateProfile,
    SwitchProfile,
    DeleteProfile,
    RenameProfile,
    ApplyTemplate,
    ImportProfile,
    SaveRecord,
    DeleteRecord,
    AssignRecord,
    ResetProfile,
    ImportTemplates,
    DeleteTemplate,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(
    tag = "operation",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum OwnerLibraryMutation {
    CreateProfile {
        id: String,
        name: String,
        description: String,
    },
    SwitchProfile {
        id: String,
    },
    DeleteProfile {
        id: String,
    },
    RenameProfile {
        id: String,
        name: String,
    },
    ApplyTemplate {
        entry: OwnerLibraryEntry,
        profile_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        additional_entries: Option<Vec<OwnerLibraryEntry>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        templates: Option<Vec<Value>>,
    },
    ImportProfile {
        profile: OwnerLibraryProfile,
        entries: Vec<OwnerLibraryEntry>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        templates: Option<Vec<Value>>,
    },
    SaveRecord {
        kind: AutomationKind,
        record: Value,
        profile_id: String,
    },
    DeleteRecord {
        kind: AutomationKind,
        id: String,
    },
    AssignRecord {
        kind: AutomationKind,
        id: String,
        profile_id: String,
    },
    ResetProfile {
        profile_id: String,
        profile_generation: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind: Option<AutomationKind>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        record_id: Option<String>,
    },
    ImportTemplates {
        templates: Vec<Value>,
    },
    DeleteTemplate {
        id: String,
    },
}
impl OwnerLibraryMutation {
    pub fn operation(&self) -> OwnerLibraryOperation {
        match self {
            Self::CreateProfile { .. } => OwnerLibraryOperation::CreateProfile,
            Self::SwitchProfile { .. } => OwnerLibraryOperation::SwitchProfile,
            Self::DeleteProfile { .. } => OwnerLibraryOperation::DeleteProfile,
            Self::RenameProfile { .. } => OwnerLibraryOperation::RenameProfile,
            Self::ApplyTemplate { .. } => OwnerLibraryOperation::ApplyTemplate,
            Self::ImportProfile { .. } => OwnerLibraryOperation::ImportProfile,
            Self::SaveRecord { .. } => OwnerLibraryOperation::SaveRecord,
            Self::DeleteRecord { .. } => OwnerLibraryOperation::DeleteRecord,
            Self::AssignRecord { .. } => OwnerLibraryOperation::AssignRecord,
            Self::ResetProfile { .. } => OwnerLibraryOperation::ResetProfile,
            Self::ImportTemplates { .. } => OwnerLibraryOperation::ImportTemplates,
            Self::DeleteTemplate { .. } => OwnerLibraryOperation::DeleteTemplate,
        }
    }
    pub fn target(&self) -> &str {
        match self {
            Self::CreateProfile { id, .. }
            | Self::SwitchProfile { id }
            | Self::DeleteProfile { id }
            | Self::RenameProfile { id, .. }
            | Self::DeleteRecord { id, .. }
            | Self::AssignRecord { id, .. }
            | Self::DeleteTemplate { id } => id,
            Self::SaveRecord { record, .. } => {
                record.get("id").and_then(Value::as_str).unwrap_or_default()
            }
            Self::ApplyTemplate { profile_id, .. } | Self::ResetProfile { profile_id, .. } => {
                profile_id
            }
            Self::ImportProfile { profile, .. } => &profile.id,
            Self::ImportTemplates { .. } => "templates",
        }
    }
}

/// Exact remote identity of a Cloud document staged for local review. It is
/// evidence bound to one review, never authority to send or apply data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibraryCloudProvenance {
    pub origin: String,
    pub account_id: String,
    pub document_id: String,
    pub revision: String,
    pub sha256: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibrarySubmit {
    pub mutation: OwnerLibraryMutation,
    pub expected_revision: String,
    pub definition_digest: String,
    pub host_id: String,
    pub host_instance_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<OwnerLibraryCloudProvenance>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibrarySnapshot {
    pub host_id: String,
    pub host_instance_id: String,
    pub revision: String,
    pub definition_digest: String,
    /// Exact current generation of every live owning profile, including
    /// `default`. Generation is snapshot metadata, not editable catalog data.
    pub profile_generations: std::collections::BTreeMap<String, u32>,
    pub catalog: OwnerLibraryCatalog,
    pub definitions: Value,
    pub resource_versions: Vec<ResourceVersion>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibraryIntent {
    pub command_id: String,
    pub operation: OwnerLibraryOperation,
    pub target: String,
    pub expected_revision: String,
    pub definition_digest: String,
    pub command_hash: String,
    pub host_instance_id: String,
    pub created_at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<OwnerLibraryCloudProvenance>,
}

super::owner_outcome::journal_outcome!(OwnerLibraryOutcome);

super::owner_outcome::journal_receipt!(OwnerLibraryReceipt {
    catalog_digest: String,
    definition_digest: String,
    versions_digest: String,
    affected_resources: u32,
});

super::owner_outcome::journal_record!(OwnerLibraryRecord {
    intent: OwnerLibraryIntent,
    outcome: OwnerLibraryOutcome,
    receipt: Option<OwnerLibraryReceipt>
});

super::owner_outcome::journal_state!(OwnerLibraryState {
    intent: OwnerLibraryIntent,
    record: OwnerLibraryRecord
});

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibraryAcknowledgement {
    pub value: OwnerLibraryReceipt,
    pub resource_versions: Vec<ResourceVersion>,
    pub command: CommandReceipt,
    pub host_instance_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibrarySubmission {
    pub state: OwnerLibraryState,
    pub acknowledgement: Option<OwnerLibraryAcknowledgement>,
}

/// Observable phase of one exact owner-library command. Terminal phases are
/// published only after the metadata journal resolution attempt; they never
/// carry record source or secret-bearing configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum OwnerLibraryCommandPhase {
    Accepted,
    Started,
    Succeeded,
    Rejected,
    Unconfirmed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibraryCommandStatus {
    pub host_id: String,
    pub host_instance_id: String,
    pub command_id: String,
    pub operation: OwnerLibraryOperation,
    pub target: String,
    pub phase: OwnerLibraryCommandPhase,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibraryReviewUnknown {
    pub command_id: String,
    pub acknowledge_unknown: bool,
}

pub const OWNER_LIBRARY_HISTORY_MAX_LIMIT: u32 = 50;
pub const OWNER_LIBRARY_HISTORY_MAX_BYTES: usize = 1024 * 1024;
const MAX_SAFE_HISTORY_CURSOR: i64 = 9_007_199_254_740_991;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum OwnerLibraryHistoryPayloadState {
    None,
    Full,
    Digest,
    Redacted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum OwnerLibraryRecordOperation {
    RecordCreate,
    RecordUpdate,
    RecordDelete,
    RecordTransfer,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibraryHistoryQuery {
    pub host_id: String,
    pub profile_id: String,
    pub profile_generation: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    pub limit: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibraryHistoryEntry {
    pub history_id: String,
    pub host_id: String,
    pub command_id: String,
    pub library_revision: String,
    pub group_id: String,
    pub parent_operation: OwnerLibraryOperation,
    pub operation: OwnerLibraryRecordOperation,
    pub profile_id: String,
    pub profile_generation: u32,
    pub record_kind: AutomationKind,
    pub record_id: String,
    pub record_revision: String,
    pub before_owner_profile_id: Option<String>,
    pub after_owner_profile_id: Option<String>,
    pub before_payload_state: OwnerLibraryHistoryPayloadState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before_digest: Option<String>,
    pub after_payload_state: OwnerLibraryHistoryPayloadState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_digest: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_principal_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_session_id: Option<String>,
    pub created_at: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibraryHistoryPage {
    pub host_id: String,
    pub profile_id: String,
    pub profile_generation: u32,
    pub reviewed_history_id: String,
    pub items: Vec<OwnerLibraryHistoryEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_before: Option<String>,
    pub truncated: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibraryProfileReview {
    pub host_id: String,
    pub profile_id: String,
    pub profile_generation: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnerLibraryProfileReviewState {
    pub host_id: String,
    pub profile_id: String,
    pub profile_generation: u32,
    pub reviewed_history_id: String,
    pub updated_at: i64,
}

/// Validates a scoped review watermark mutation. Reviewing never crosses a
/// host or a tombstoned profile generation.
pub fn validate_owner_library_profile_review(
    input: &OwnerLibraryProfileReview,
) -> Result<(), OperationError> {
    if !library_record_id(&input.host_id)
        || !library_profile_id(&input.profile_id)
        || input.profile_generation == 0
    {
        return Err(OperationError::invalid(
            "invalid automation profile review scope",
        ));
    }
    Ok(())
}

fn history_cursor(value: &str) -> bool {
    value.parse::<i64>().ok().is_some_and(|cursor| {
        cursor > 0 && cursor <= MAX_SAFE_HISTORY_CURSOR && cursor.to_string() == value
    })
}

/// Validates the owner-only scoped history read. Generation is part of the
/// cursor domain: a stale generation must never silently read a recreated profile.
pub fn validate_owner_library_history_query(
    input: &OwnerLibraryHistoryQuery,
) -> Result<(), OperationError> {
    if !library_record_id(&input.host_id)
        || !library_profile_id(&input.profile_id)
        || input.profile_generation == 0
        || !(1..=OWNER_LIBRARY_HISTORY_MAX_LIMIT).contains(&input.limit)
        || input
            .before
            .as_deref()
            .is_some_and(|cursor| !history_cursor(cursor))
    {
        return Err(OperationError::invalid(
            "invalid automation profile history query",
        ));
    }
    Ok(())
}

/// Cross-language library encoding: keys sort by Unicode scalar value, numeric
/// integers stay exact, and floating-point values use ECMAScript formatting.
/// In particular, a parsed legacy `1.0` has the same encoding as browser `1`.
/// This is private to the new library protocol; other command hashes retain
/// their existing format. Browsers must reject integers they cannot represent.
pub fn owner_library_canonical_json(value: &Value) -> String {
    fn write(value: &Value, output: &mut String) {
        match value {
            Value::Object(values) => {
                let sorted: std::collections::BTreeMap<_, _> = values.iter().collect();
                output.push('{');
                for (index, (key, value)) in sorted.into_iter().enumerate() {
                    if index > 0 {
                        output.push(',');
                    }
                    output.push_str(&Value::String(key.clone()).to_string());
                    output.push(':');
                    write(value, output);
                }
                output.push('}');
            }
            Value::Array(values) => {
                output.push('[');
                for (index, value) in values.iter().enumerate() {
                    if index > 0 {
                        output.push(',');
                    }
                    write(value, output);
                }
                output.push(']');
            }
            Value::Number(number) => {
                if let Some(integer) = number.as_i64() {
                    output.push_str(&integer.to_string());
                } else if let Some(integer) = number.as_u64() {
                    output.push_str(&integer.to_string());
                } else if let Some(float) = number.as_f64() {
                    output.push_str(ryu_js::Buffer::new().format_finite(float));
                } else {
                    output.push_str(&number.to_string());
                }
            }
            other => output.push_str(&other.to_string()),
        }
    }
    let mut output = String::new();
    write(value, &mut output);
    output
}

pub fn owner_library_digest(value: &Value) -> String {
    crate::collaboration::hash_secret(&owner_library_canonical_json(value))
}

pub fn owner_library_versions_digest(versions: &[ResourceVersion]) -> String {
    owner_library_digest(&json!(versions))
}

/// The universe includes source and family-qualified revisions. In particular,
/// a new row invalidates a previously displayed global profile switch.
pub fn owner_library_definition_digest(
    definitions: &Value,
    versions: &[ResourceVersion],
) -> String {
    let rows = |key: &str| {
        let mut rows = definitions
            .get(key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        rows.sort_by(|left, right| {
            left.get("id")
                .and_then(Value::as_str)
                .cmp(&right.get("id").and_then(Value::as_str))
        });
        rows
    };
    let mut versions = versions.to_vec();
    versions.sort_by(|left, right| (&left.scope, &left.id).cmp(&(&right.scope, &right.id)));
    owner_library_digest(
        &json!({"actions":rows("actions"),"events":rows("events"),"resourceVersions":versions}),
    )
}

pub fn owner_library_command_params(
    mutation: &OwnerLibraryMutation,
    definition_digest: &str,
) -> Value {
    json!({"mutation":mutation,"definitionDigest":definition_digest})
}

pub fn owner_library_command_hash(input: &OwnerLibrarySubmit) -> String {
    let mut params = owner_library_command_params(&input.mutation, &input.definition_digest);
    if let Some(provenance) = &input.provenance {
        params["cloudProvenance"] = json!(provenance);
    }
    owner_library_digest(&json!({
        "method":"automation.library.apply",
        "params":params,
        "expectedRevision":input.expected_revision,
    }))
}

pub fn validate_owner_library_submit(input: &OwnerLibrarySubmit) -> Result<(), OperationError> {
    let valid_revision = input
        .expected_revision
        .parse::<i64>()
        .ok()
        .is_some_and(|value| value >= 0 && value.to_string() == input.expected_revision);
    if !valid_revision
        || !library_hash(&input.definition_digest)
        || !crate::collaboration::valid_command_id(&input.host_id)
        || !crate::collaboration::valid_command_id(&input.host_instance_id)
    {
        return Err(OperationError::invalid(
            "invalid reviewed library identity or version",
        ));
    }
    if let Some(provenance) = &input.provenance {
        // Std-only Cloud identity checks: owner library must work offline
        // without the optional cloud-auth/uuid features.
        let origin_valid = {
            let origin = provenance.origin.as_str();
            let scheme_len = origin
                .find("://")
                .filter(|index| *index == 5 || *index == 4)
                .unwrap_or(usize::MAX);
            let scheme = origin.get(..scheme_len).unwrap_or_default();
            let rest = origin.get(scheme_len + 3..).unwrap_or_default();
            (scheme == "https" || scheme == "http")
                && !rest.is_empty()
                && !rest.contains('@')
                && !rest.contains('/')
                && !rest.contains('?')
                && !rest.contains('#')
                && rest.chars().all(|ch| !ch.is_control())
        };
        let document_valid = provenance.document_id.len() == 36
            && provenance
                .document_id
                .chars()
                .enumerate()
                .all(|(index, ch)| {
                    if [8, 13, 18, 23].contains(&index) {
                        ch == '-'
                    } else {
                        ch.is_ascii_hexdigit()
                    }
                })
            && provenance
                .revision
                .parse::<i64>()
                .is_ok_and(|value| value > 0 && value.to_string() == provenance.revision);
        let sha_valid = provenance.sha256.len() == 64
            && provenance
                .sha256
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        let mutation_valid = matches!(
            &input.mutation,
            OwnerLibraryMutation::ImportProfile { .. }
                | OwnerLibraryMutation::ImportTemplates { .. }
        );
        if !origin_valid
            || !document_valid
            || !sha_valid
            || provenance.account_id.is_empty()
            || !mutation_valid
        {
            return Err(OperationError::invalid(
                "invalid Cloud provenance for library import",
            ));
        }
    }
    let mut targets = std::collections::BTreeSet::new();
    let mut check_entry = |entry: &OwnerLibraryEntry| -> Result<(), OperationError> {
        if entry.actions.is_empty() || entry.actions.len() > 8 {
            return Err(OperationError::invalid(
                "a template requires one to eight actions",
            ));
        }
        for (kind, record) in entry
            .actions
            .iter()
            .map(|record| (AutomationKind::Action, record))
            .chain(std::iter::once((AutomationKind::Event, &entry.event)))
        {
            super::owner_definition::validate_source(record)?;
            let id = record.get("id").and_then(Value::as_str).unwrap_or_default();
            if !library_record_id(id)
                || !record
                    .get("name")
                    .and_then(Value::as_str)
                    .is_some_and(|name| !name.trim().is_empty())
                || !record.get("enabled").is_some_and(Value::is_boolean)
            {
                return Err(OperationError::invalid(
                    "library graph records require explicit IDs, names and enablement",
                ));
            }
            let family = match kind {
                AutomationKind::Action => "action",
                AutomationKind::Event => "event",
            };
            if !targets.insert((family, id.to_owned())) || targets.len() > OWNER_LIBRARY_MAX_RECORDS
            {
                return Err(OperationError::invalid(
                    "library graph contains duplicate or excessive targets",
                ));
            }
        }
        let actions = entry
            .event
            .get("actionIds")
            .and_then(Value::as_array)
            .ok_or_else(|| OperationError::invalid("template event requires actionIds"))?;
        let expected: Vec<_> = entry
            .actions
            .iter()
            .map(|record| record["id"].clone())
            .collect();
        if *actions != expected {
            return Err(OperationError::invalid(
                "template event must reference its exact ordered actions",
            ));
        }
        Ok(())
    };
    match &input.mutation {
        OwnerLibraryMutation::CreateProfile {
            id,
            name,
            description,
        } => {
            if !library_profile_id(id)
                || id == "default"
                || name.trim().is_empty()
                || name.chars().count() > 80
                || description.chars().count() > 500
            {
                return Err(OperationError::invalid("invalid profile descriptor"));
            }
        }
        OwnerLibraryMutation::SwitchProfile { id } => {
            if !library_profile_id(id) {
                return Err(OperationError::invalid("invalid profile ID"));
            }
        }
        OwnerLibraryMutation::DeleteProfile { id } => {
            if !library_profile_id(id) || id == "default" {
                return Err(OperationError::invalid("invalid profile ID"));
            }
        }
        OwnerLibraryMutation::RenameProfile { id, name } => {
            if !library_profile_id(id)
                || id == "default"
                || name.trim().is_empty()
                || name.chars().count() > 80
            {
                return Err(OperationError::invalid("invalid profile rename"));
            }
        }
        OwnerLibraryMutation::ApplyTemplate {
            entry,
            profile_id,
            additional_entries,
            ..
        } => {
            if !library_profile_id(profile_id) {
                return Err(OperationError::invalid("invalid profile ID"));
            }
            check_entry(entry)?;
            if let Some(entries) = additional_entries {
                if entries.len() > 31 {
                    return Err(OperationError::invalid(
                        "at most 32 templates per application",
                    ));
                }
                for entry in entries {
                    check_entry(entry)?;
                }
            }
        }
        OwnerLibraryMutation::ImportProfile {
            profile, entries, ..
        } => {
            if !library_profile_id(&profile.id)
                || profile.id == "default"
                || profile.name.trim().is_empty()
                || profile.name.chars().count() > 80
                || profile.description.chars().count() > 500
                || entries.is_empty()
                || entries.len() > 32
            {
                return Err(OperationError::invalid("invalid imported profile"));
            }
            for entry in entries {
                check_entry(entry)?;
            }
        }
        OwnerLibraryMutation::SaveRecord {
            kind,
            record,
            profile_id,
        } => {
            super::owner_definition::validate_source(record)?;
            let id = record.get("id").and_then(Value::as_str).unwrap_or_default();
            let family_valid = match kind {
                AutomationKind::Action => record
                    .get("typeId")
                    .and_then(Value::as_str)
                    .is_some_and(|value| !value.trim().is_empty()),
                AutomationKind::Event => {
                    record
                        .get("trigger")
                        .and_then(Value::as_str)
                        .is_some_and(|value| !value.trim().is_empty())
                        && record.get("actionIds").is_some_and(Value::is_array)
                }
            };
            if !library_record_id(id)
                || !library_profile_id(profile_id)
                || !family_valid
                || !record
                    .get("name")
                    .and_then(Value::as_str)
                    .is_some_and(|name| !name.trim().is_empty())
                || !record.get("enabled").is_some_and(Value::is_boolean)
            {
                return Err(OperationError::invalid("invalid owned record save"));
            }
        }
        OwnerLibraryMutation::DeleteRecord { id, .. } => {
            if !library_record_id(id) {
                return Err(OperationError::invalid("invalid owned record deletion"));
            }
        }
        OwnerLibraryMutation::AssignRecord { id, profile_id, .. } => {
            if !library_record_id(id) || !library_profile_id(profile_id) {
                return Err(OperationError::invalid("invalid membership target"));
            }
        }
        OwnerLibraryMutation::ResetProfile {
            profile_id,
            profile_generation,
            kind,
            record_id,
        } => {
            if !library_profile_id(profile_id)
                || *profile_generation == 0
                || (record_id.is_some() && kind.is_none())
                || record_id
                    .as_deref()
                    .is_some_and(|id| !library_record_id(id))
            {
                return Err(OperationError::invalid("invalid profile reset scope"));
            }
        }
        OwnerLibraryMutation::ImportTemplates { templates } => {
            if templates.is_empty() || templates.len() > 128 {
                return Err(OperationError::invalid("invalid template import size"));
            }
            for template in templates {
                super::owner_definition::validate_source(template)?;
            }
        }
        OwnerLibraryMutation::DeleteTemplate { id } => {
            if !library_profile_id(id) {
                return Err(OperationError::invalid("invalid template ID"));
            }
        }
    }
    let templates = match &input.mutation {
        OwnerLibraryMutation::ApplyTemplate { templates, .. }
        | OwnerLibraryMutation::ImportProfile { templates, .. } => templates.as_ref(),
        _ => None,
    };
    if let Some(templates) = templates {
        if templates.len() > 128 {
            return Err(OperationError::invalid("invalid template import size"));
        }
        for template in templates {
            super::owner_definition::validate_source(template)?;
        }
    }
    if serde_json::to_vec(input)
        .map_err(|_| OperationError::invalid("invalid library input"))?
        .len()
        > OWNER_LIBRARY_MAX_BYTES
    {
        return Err(OperationError {
            code: "too_large",
            message: "library submission exceeds its byte budget".into(),
            data: None,
        });
    }
    Ok(())
}

pub(crate) fn library_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
pub(crate) fn library_record_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.trim() == value
        && !value.contains('*')
        && !value.chars().any(char::is_control)
}
pub(crate) fn library_profile_id(value: &str) -> bool {
    !value.is_empty()
        && value.chars().count() <= 64
        && value.trim() == value
        && !value.chars().any(char::is_control)
}

#[cfg(all(test, feature = "persistence"))]
mod tests;
