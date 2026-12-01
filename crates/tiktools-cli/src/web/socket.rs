use super::{
    json, owner_request_bytes, App, Arc, ControlClient, ControlEvent, Duration, IntoResponse,
    JoinSet, Response, State, StatusCode, Value, MAX_OWNER_LIBRARY_REQUEST_BYTES,
    MAX_OWNER_RESPONSE_BYTES,
};
use axum::body::Body;
use axum::extract::Request;
use futures_util::{SinkExt, StreamExt};
use hyper_util::rt::TokioIo;
use tokio_tungstenite::tungstenite::handshake::server::{
    create_response, Request as HandshakeRequest,
};
use tokio_tungstenite::tungstenite::protocol::{Role, WebSocketConfig};
use tokio_tungstenite::tungstenite::Message;

pub(super) async fn upgrade(State(app): State<Arc<App>>, mut request: Request<Body>) -> Response {
    if !app.same_origin(request.headers()) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Some(session_token) = app.authorized_token(request.headers()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Ok(permit) = app.clients.clone().try_acquire_owned() else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    let client = match ControlClient::connect().await {
        Ok(client) => client,
        Err(_) => return (StatusCode::SERVICE_UNAVAILABLE, "host_unavailable").into_response(),
    };

    let upgrade = hyper::upgrade::on(&mut request);
    let mut handshake = match HandshakeRequest::builder()
        .method(request.method())
        .uri(request.uri())
        .version(request.version())
        .body(())
    {
        Ok(handshake) => handshake,
        Err(_) => return StatusCode::BAD_REQUEST.into_response(),
    };
    *handshake.headers_mut() = request.headers().clone();
    let handshake_response = match create_response(&handshake) {
        Ok(response) => response,
        Err(_) => return StatusCode::BAD_REQUEST.into_response(),
    };

    let mut config = WebSocketConfig::default();
    config.max_message_size = Some(MAX_OWNER_LIBRARY_REQUEST_BYTES);
    config.max_frame_size = Some(MAX_OWNER_LIBRARY_REQUEST_BYTES);

    tokio::spawn(async move {
        let upgraded = match upgrade.await {
            Ok(upgraded) => upgraded,
            Err(_) => return,
        };
        let socket = tokio_tungstenite::WebSocketStream::from_raw_socket(
            TokioIo::new(upgraded),
            Role::Server,
            Some(config),
        )
        .await;
        let _permit = permit;
        socket_loop(socket, client, app, session_token).await;
    });

    let mut response = Response::builder()
        .status(handshake_response.status())
        .body(Body::empty())
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    *response.headers_mut() = handshake_response.headers().clone();
    response
}

async fn socket_loop(
    mut socket: tokio_tungstenite::WebSocketStream<TokioIo<hyper::upgrade::Upgraded>>,
    client: ControlClient,
    app: Arc<App>,
    session_token: String,
) {
    let mut stopping = app.stopping.subscribe();
    if *stopping.borrow() {
        return;
    }
    let mut events = client.subscribe();
    let mut calls = JoinSet::new();
    let mut session_clock = tokio::time::interval(Duration::from_secs(10));
    loop {
        let outgoing = tokio::select! {
            _ = stopping.changed() => break,
            _ = session_clock.tick() => {
                // An open, authenticated socket is activity: slide this
                // session's idle window so a working tab is never logged out.
                // The absolute ceiling still ends the session eventually, and
                // a revoked session closes its socket instead of inheriting
                // the keep-alive of whichever browser paired next.
                if !app.touch_session_token(&session_token) || client.is_closed() { break; }
                continue;
            }
            message = socket.next() => {
                let raw = match message {
                    Some(Ok(Message::Text(raw))) => raw,
                    Some(Ok(Message::Ping(_) | Message::Pong(_) | Message::Frame(_))) => continue,
                    _ => break,
                };
                let Ok(request) = serde_json::from_str::<Value>(&raw) else { break; };
                let id = request.get("id").cloned().unwrap_or(Value::Null);
                let method = request.get("method").and_then(Value::as_str).unwrap_or("").to_string();
                if raw.len() > owner_request_bytes(&method) {
                    rpc_error(id, "too_large", "request exceeds its method size limit")
                } else if calls.len() >= 32 {
                    rpc_error(id, "overloaded", "too many pending calls")
                } else if request.get("jsonrpc").and_then(Value::as_str) != Some("2.0") || method.is_empty() || !(id.is_string() || id.is_number()) {
                    rpc_error(id, "invalid_request", "expected a JSON-RPC request with an id")
                } else {
                    let client = client.clone();
                    calls.spawn(async move {
                        let metadata = match request.get("meta").filter(|meta|!meta.is_null()) {
                            Some(meta) => match serde_json::from_value::<tiktools_control_api::RequestMetadata>(meta.clone()) {
                                Ok(meta) => Some(meta),
                                Err(_) => return rpc_error(id, "invalid_params", "invalid request metadata"),
                            },
                            None => None,
                        };
                        match client.call_value_with_meta(&method, request.get("params").cloned().unwrap_or(json!({})), metadata).await {
                            Ok(result) => {
                                let mut response = json!({"type": "rpc-response", "response": {"jsonrpc": "2.0", "id": id, "result": result.result}});
                                if let Some(meta) = result.meta { response["response"]["meta"] = json!(meta); }
                                response
                            },
                            Err(error) => {
                                let mut response = rpc_error(id, &error.code, &error.message);
                                if let Some(data) = error.data { response["response"]["error"]["data"] = data; }
                                response
                            },
                        }
                    });
                    continue;
                }
            }
            result = calls.join_next(), if !calls.is_empty() => {
                match result { Some(Ok(value)) => value, _ => break }
            }
            event = events.recv() => {
                match event {
                    Ok(ControlEvent::Domain(event)) => tiktools_control_api::event_notification(&event),
                    Ok(ControlEvent::Reliable(event)) => json!({"jsonrpc":"2.0","method":"event","params":event}),
                    Ok(ControlEvent::Gap { lost }) => json!({"jsonrpc":"2.0", "method":"event.gap", "params":{"lost":lost}}),
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(lost)) => json!({"jsonrpc":"2.0", "method":"event.gap", "params":{"lost":lost}}),
                    Err(_) => break,
                }
            }
        };
        let text = bounded_owner_message(outgoing);
        if !matches!(
            tokio::time::timeout(
                Duration::from_secs(5),
                socket.send(Message::Text(text.into()))
            )
            .await,
            Ok(Ok(()))
        ) {
            break;
        }
    }
    calls.abort_all();
}

fn rpc_error(id: Value, code: &str, message: &str) -> Value {
    json!({"type":"rpc-response", "response":{"jsonrpc":"2.0", "id":id, "error":{"code":code, "message":message}}})
}

/// The loopback Owner adapter carries complete source reviews. Request limits
/// and the separately negotiated remote gateway frame limits stay unchanged.
pub(super) fn bounded_owner_message(outgoing: Value) -> String {
    let text = outgoing.to_string();
    if text.len() <= MAX_OWNER_RESPONSE_BYTES {
        return text;
    }
    let bounded = if let Some(id) = outgoing
        .get("response")
        .and_then(|response| response.get("id"))
    {
        rpc_error(
            id.clone(),
            "too_large",
            "local owner response exceeds its bounded size limit",
        )
    } else {
        json!({"jsonrpc":"2.0","method":"event.gap","params":{"lost":1,"resync":true}})
    };
    let encoded = bounded.to_string();
    if encoded.len() <= MAX_OWNER_RESPONSE_BYTES {
        encoded
    } else {
        rpc_error(
            Value::Null,
            "too_large",
            "local owner response exceeds its bounded size limit",
        )
        .to_string()
    }
}
