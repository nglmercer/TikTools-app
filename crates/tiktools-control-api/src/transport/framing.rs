//! NDJSON line framing, request limits, and response encoding.

use crate::{ApiError, ControlApi, RpcResponse};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt};

/// Ordinary request-line allowance (bytes, including the newline).
pub const MAX_REQUEST_BYTES: usize = 1024 * 1024;

/// Local-Owner methods whose input is a whole document: a complete library
/// transaction, or a backup manifest uploaded from or applied to a local file.
/// Remote gateways keep their own smaller negotiated request allowance.
pub const MAX_OWNER_LIBRARY_PARAMS_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_OWNER_LIBRARY_REQUEST_BYTES: usize = MAX_OWNER_LIBRARY_PARAMS_BYTES + 64 * 1024;

fn has_document_input(method: &str) -> bool {
    matches!(
        method,
        "automation.library.submit"
            | "automation.library.enqueue"
            | "cloud.backup.createNamed"
            | "cloud.backup.preview"
            | "cloud.backup.restore"
    )
}

pub fn owner_request_bytes(method: &str) -> usize {
    if has_document_input(method) {
        MAX_OWNER_LIBRARY_REQUEST_BYTES
    } else {
        MAX_REQUEST_BYTES
    }
}

pub fn owner_params_bytes(method: &str) -> usize {
    if has_document_input(method) {
        MAX_OWNER_LIBRARY_PARAMS_BYTES
    } else {
        MAX_PARAMS_BYTES
    }
}

/// Local Owner responses carry bounded saved-source reviews plus metadata.
/// This is not a request limit or a remote gateway negotiation allowance.
pub const MAX_OWNER_RESPONSE_BYTES: usize = 8 * 1024 * 1024;

/// Hard cap for the serialized `params` payload of one request.
pub const MAX_PARAMS_BYTES: usize = 256 * 1024;

pub(crate) enum LineOutcome {
    Ok,
    TooLarge,
}

/// Bytes of an overlong line kept for request-id recovery, so the
/// `too_large` error still correlates with the pending call instead of
/// hanging it until timeout. Must cover the `{"jsonrpc","id",...}` prefix.
const ID_PREFIX_RECOVERY_BYTES: usize = 256;

/// Per-connection NDJSON buffer. Progress belongs to the connection, not
/// the read future: the server also polls host events while awaiting input.
pub(crate) struct CappedLine {
    bytes: Vec<u8>,
    limit: usize,
    too_large: bool,
    finished: bool,
}

impl CappedLine {
    /// The dispatcher applies the ordinary limit to non-document methods.
    pub(crate) fn request() -> Self {
        Self::new(MAX_OWNER_LIBRARY_REQUEST_BYTES)
    }

    pub(crate) fn owner_response() -> Self {
        Self::new(MAX_OWNER_RESPONSE_BYTES)
    }

    fn new(limit: usize) -> Self {
        Self {
            bytes: Vec::with_capacity(4096),
            limit,
            too_large: false,
            finished: false,
        }
    }

    pub(crate) fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Reads through the line terminator. Overlong lines keep only a short
    /// request ID prefix and the remaining bytes are discarded.
    pub(crate) async fn read<R>(&mut self, reader: &mut R) -> std::io::Result<Option<LineOutcome>>
    where
        R: AsyncBufRead + Unpin,
    {
        if self.finished {
            self.bytes.clear();
            self.too_large = false;
            self.finished = false;
        }

        loop {
            let chunk = reader.fill_buf().await?;
            if chunk.is_empty() {
                self.finished = true;
                return Ok((!self.too_large && !self.bytes.is_empty()).then_some(LineOutcome::Ok));
            }

            let end = chunk.iter().position(|byte| *byte == b'\n');
            let take = end.map_or(chunk.len(), |index| index + 1);
            if !self.too_large {
                if take > self.limit - self.bytes.len() {
                    self.too_large = true;
                    let room = ID_PREFIX_RECOVERY_BYTES.saturating_sub(self.bytes.len());
                    self.bytes.extend_from_slice(&chunk[..take.min(room)]);
                    self.bytes.truncate(ID_PREFIX_RECOVERY_BYTES);
                } else {
                    self.bytes.extend_from_slice(&chunk[..take]);
                }
            }
            reader.consume(take);

            if end.is_some() {
                self.finished = true;
                return Ok(Some(if self.too_large {
                    LineOutcome::TooLarge
                } else {
                    LineOutcome::Ok
                }));
            }
        }
    }
}

pub(crate) async fn execute_line(api: &ControlApi, line: &[u8]) -> RpcResponse {
    let text = String::from_utf8_lossy(line);
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return RpcResponse::error(
            crate::RpcId::Null,
            ApiError::invalid_params("empty request"),
        );
    }
    match serde_json::from_str::<serde_json::Value>(trimmed) {
        Ok(raw) => {
            let method = raw
                .get("method")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            if line.len() > owner_request_bytes(method) {
                RpcResponse::error(crate::RpcId::extract(&raw), ApiError::too_large())
            } else {
                api.execute_value(&raw).await
            }
        }
        Err(error) => RpcResponse::error(
            crate::RpcId::extract_from_prefix(trimmed),
            ApiError::invalid_params(format!("invalid JSON: {error}")),
        ),
    }
}

pub(crate) async fn write_response<W>(writer: &mut W, response: &RpcResponse) -> std::io::Result<()>
where
    W: AsyncWrite + Unpin,
{
    let mut bytes = serde_json::to_vec(response)
        .unwrap_or_else(|_| b"{\"jsonrpc\":\"2.0\",\"id\":null}".to_vec());
    if bytes.len() >= MAX_OWNER_RESPONSE_BYTES {
        bytes = serde_json::to_vec(&RpcResponse::error(
            response.id.clone(),
            ApiError::new(
                "too_large",
                "local owner response exceeds its bounded size limit",
            ),
        ))
        .map_err(std::io::Error::other)?;
    }
    bytes.push(b'\n');
    writer.write_all(&bytes).await?;
    writer.flush().await
}

/// Writes one JSON-RPC notification line (domain event or event gap).
pub(crate) async fn write_notification<W>(
    writer: &mut W,
    notification: &serde_json::Value,
) -> std::io::Result<()>
where
    W: AsyncWrite + Unpin,
{
    let mut bytes = serde_json::to_vec(notification).unwrap_or_else(|_| b"{}".to_vec());
    if bytes.len() >= MAX_OWNER_RESPONSE_BYTES {
        bytes = serde_json::to_vec(&crate::gap_notification(1)).map_err(std::io::Error::other)?;
    }
    bytes.push(b'\n');
    writer.write_all(&bytes).await?;
    writer.flush().await
}
