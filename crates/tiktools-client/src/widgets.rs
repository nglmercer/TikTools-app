//! Typed `widgets.*` methods.

use super::TikToolsClient;
use tiktools_control_api::modules::widgets::{
    WidgetDocument, WidgetDocumentSaveResult, WidgetDocumentSummary, WidgetsCopyResult,
    WidgetsDocumentCreateParams, WidgetsDocumentEnsureParams, WidgetsDocumentIdParams,
    WidgetsDocumentSaveParams, WidgetsStatusResult,
};
use tiktools_control_api::modules::Empty;
use tiktools_control_api::ClientError;

/// RPC names this module covers. Each typed method below calls
/// through its constant, so the coverage list and the methods
/// cannot drift apart; the parity test pins the list to the registry.
pub(crate) const METHODS: &[&str] = &[
    WIDGETS_STATUS,
    WIDGETS_DOCUMENTS_LIST,
    WIDGETS_DOCUMENTS_CREATE,
    WIDGETS_DOCUMENTS_ENSURE,
    WIDGETS_DOCUMENTS_GET,
    WIDGETS_DOCUMENTS_SAVE,
    WIDGETS_DOCUMENTS_DELETE,
    WIDGETS_COPY_DOCUMENT_URL,
];

const WIDGETS_STATUS: &str = "widgets.status";
const WIDGETS_DOCUMENTS_LIST: &str = "widgets.documentsList";
const WIDGETS_DOCUMENTS_CREATE: &str = "widgets.documentsCreate";
const WIDGETS_DOCUMENTS_ENSURE: &str = "widgets.documentsEnsure";
const WIDGETS_DOCUMENTS_GET: &str = "widgets.documentsGet";
const WIDGETS_DOCUMENTS_SAVE: &str = "widgets.documentsSave";
const WIDGETS_DOCUMENTS_DELETE: &str = "widgets.documentsDelete";
const WIDGETS_COPY_DOCUMENT_URL: &str = "widgets.copyDocumentUrl";

impl TikToolsClient {
    /// Resolves OBS widget readiness without touching the browser.
    /// RPC method `widgets.status`.
    pub async fn widgets_status(&self) -> Result<WidgetsStatusResult, ClientError> {
        self.call(WIDGETS_STATUS, Empty::default()).await
    }
    /// Lists local widget documents, seeding built-in defaults on first use.
    /// RPC method `widgets.documentsList`.
    pub async fn widgets_documents_list(&self) -> Result<Vec<WidgetDocumentSummary>, ClientError> {
        self.call(WIDGETS_DOCUMENTS_LIST, Empty::default()).await
    }
    /// Creates a local widget document from a starter template kind.
    /// RPC method `widgets.documentsCreate`.
    pub async fn widgets_documents_create(
        &self,
        params: WidgetsDocumentCreateParams,
    ) -> Result<WidgetDocument, ClientError> {
        self.call(WIDGETS_DOCUMENTS_CREATE, params).await
    }
    /// Finds (or creates) the ranking/reveal document for a ranking id.
    /// RPC method `widgets.documentsEnsure`.
    pub async fn widgets_documents_ensure(
        &self,
        params: WidgetsDocumentEnsureParams,
    ) -> Result<WidgetDocument, ClientError> {
        self.call(WIDGETS_DOCUMENTS_ENSURE, params).await
    }
    /// Reads one local widget document by id.
    /// RPC method `widgets.documentsGet`.
    pub async fn widgets_documents_get(
        &self,
        params: WidgetsDocumentIdParams,
    ) -> Result<WidgetDocument, ClientError> {
        self.call(WIDGETS_DOCUMENTS_GET, params).await
    }
    /// Saves a local widget document (validates and compiles the template).
    /// RPC method `widgets.documentsSave`.
    pub async fn widgets_documents_save(
        &self,
        params: WidgetsDocumentSaveParams,
    ) -> Result<WidgetDocumentSaveResult, ClientError> {
        self.call(WIDGETS_DOCUMENTS_SAVE, params).await
    }
    /// Deletes one local widget document.
    /// RPC method `widgets.documentsDelete`.
    pub async fn widgets_documents_delete(
        &self,
        params: WidgetsDocumentIdParams,
    ) -> Result<WidgetsCopyResult, ClientError> {
        self.call(WIDGETS_DOCUMENTS_DELETE, params).await
    }
    /// Copies the OBS Browser Source URL of a local widget document.
    /// RPC method `widgets.copyDocumentUrl`.
    pub async fn widgets_copy_document_url(
        &self,
        params: WidgetsDocumentIdParams,
    ) -> Result<WidgetsCopyResult, ClientError> {
        self.call(WIDGETS_COPY_DOCUMENT_URL, params).await
    }
}
