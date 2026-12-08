use std::sync::Arc;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
pub use tiktools_core::control::{
    WidgetDocument, WidgetDocumentSaveResult, WidgetDocumentSummary, WidgetsCopyResult,
    WidgetsState, WidgetsStatusResult,
};
use tiktools_core::AppCore;

use crate::{error::ApiError, modules::blocking_task, router::ControlRouter};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct WidgetsDocumentIdParams {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct WidgetsDocumentCreateParams {
    pub kind: String,
    #[serde(default)]
    pub ranking_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct WidgetsDocumentEnsureParams {
    pub kind: String,
    pub ranking_id: String,
    #[serde(default)]
    pub competition_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct WidgetsDocumentSaveParams {
    #[serde(default)]
    pub id: Option<String>,
    pub title: String,
    pub behavior: serde_json::Value,
    pub template: String,
}

pub fn register(router: &mut ControlRouter) {
    router.register_typed::<crate::modules::Empty, WidgetsStatusResult, _, _>(
        "widgets.status",
        "OBS widgets readiness: gateway state, loopback port, and a secret-free hint",
        false,
        |core: Arc<AppCore>, _params: crate::modules::Empty| async move {
            core.widgets_status().await.map_err(ApiError::from)
        },
    );
    router.register_typed::<crate::modules::Empty, Vec<WidgetDocumentSummary>, _, _>(
        "widgets.documentsList",
        "Local widget documents (template + behavior), seeding built-in defaults on first use",
        false,
        |core: Arc<AppCore>, _params: crate::modules::Empty| async move {
            blocking_task("widget documents list", move || {
                core.widgets_documents_list()
            })
            .await?
            .map_err(ApiError::from)
        },
    );
    router.register_typed_full::<WidgetsDocumentCreateParams, WidgetDocument, _, _>(
        "widgets.documentsCreate",
        "Creates a local widget document from the built-in starter template of a kind",
        true,
        false,
        true,
        |core: Arc<AppCore>, params: WidgetsDocumentCreateParams| async move {
            blocking_task("widget document create", move || {
                core.widgets_documents_create_with(&params.kind, params.ranking_id.as_deref())
            })
            .await?
            .map_err(ApiError::from)
        },
    );
    router.register_typed_full::<WidgetsDocumentEnsureParams, WidgetDocument, _, _>(
        "widgets.documentsEnsure",
        "Finds (or creates) the ranking/reveal document for a ranking id",
        true,
        false,
        true,
        |core: Arc<AppCore>, params: WidgetsDocumentEnsureParams| async move {
            blocking_task("widget document ensure", move || {
                core.widgets_documents_ensure(
                    &params.kind,
                    &params.ranking_id,
                    params.competition_id.as_deref(),
                )
            })
            .await?
            .map_err(ApiError::from)
        },
    );
    router.register_typed::<WidgetsDocumentIdParams, WidgetDocument, _, _>(
        "widgets.documentsGet",
        "One local widget document by id",
        false,
        |core: Arc<AppCore>, params: WidgetsDocumentIdParams| async move {
            blocking_task("widget document get", move || {
                core.widgets_documents_get(&params.id)
            })
            .await?
            .map_err(ApiError::from)
        },
    );
    router.register_typed_full::<WidgetsDocumentSaveParams, WidgetDocumentSaveResult, _, _>(
        "widgets.documentsSave",
        "Saves a local widget document: validates the template (vize) and compiles utility CSS",
        true,
        false,
        true,
        |core: Arc<AppCore>, params: WidgetsDocumentSaveParams| async move {
            blocking_task("widget document save", move || {
                core.widgets_documents_save(
                    params.id.as_deref(),
                    &params.title,
                    &params.behavior,
                    &params.template,
                )
            })
            .await?
            .map_err(ApiError::from)
        },
    );
    router.register_typed_full::<WidgetsDocumentIdParams, WidgetsCopyResult, _, _>(
        "widgets.documentsDelete",
        "Deletes one local widget document and its compiled artifacts",
        true,
        false,
        true,
        |core: Arc<AppCore>, params: WidgetsDocumentIdParams| async move {
            blocking_task("widget document delete", move || {
                core.widgets_documents_delete(&params.id)?;
                Ok::<WidgetsCopyResult, tiktools_core::control::OperationError>(WidgetsCopyResult {
                    ok: true,
                })
            })
            .await?
            .map_err(ApiError::from)
        },
    );
    router.register_typed_full::<WidgetsDocumentIdParams, WidgetsCopyResult, _, _>(
        "widgets.copyDocumentUrl",
        "Copies the OBS Browser Source URL of a local widget document to the OS clipboard; the URL is never returned",
        true,
        false,
        true,
        |core: Arc<AppCore>, params: WidgetsDocumentIdParams| async move {
            blocking_task("widget document clipboard", move || {
                core.widgets_copy_document_url(&params.id)
            })
            .await?
            .map_err(ApiError::from)
        },
    );
}

#[cfg(test)]
mod tests {
    use super::WidgetsDocumentSaveParams;
    use serde_json::json;

    #[test]
    fn document_save_params_are_typed() {
        let params: WidgetsDocumentSaveParams = serde_json::from_value(json!({
            "title": "Gift",
            "behavior": {"type": "gift-combo", "visibleMs": 4000},
            "template": "<template><p>x</p></template>"
        }))
        .unwrap();
        assert_eq!(params.id, None);
        assert_eq!(params.title, "Gift");
        assert!(
            serde_json::from_value::<WidgetsDocumentSaveParams>(json!({"title": "x"})).is_err()
        );
    }
}
