//! A loopback HTTP origin for tests: it serves the bytes registered under a
//! path and answers `404` for everything else. One read per connection,
//! `connection: close` framing, query strings ignored. Dev-dependency only.

#![forbid(unsafe_code)]
use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, Mutex},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};

/// Path (as sent by the client, without the query) to response body.
pub type Routes = Arc<Mutex<BTreeMap<String, Vec<u8>>>>;

/// One HTTP/1.1 request as a mock Cloud server reads it from its single socket
/// read: request line, lower-cased header names and the text after the blank line.
#[derive(Debug, Clone, Default)]
pub struct ParsedRequest {
    pub method: String,
    pub path: String,
    pub query: String,
    pub headers: HashMap<String, String>,
    pub body: String,
}

impl ParsedRequest {
    /// `(method, path, query, headers, body)` borrowed, for `let` destructuring.
    pub fn parts(&self) -> (&str, &str, &str, &HashMap<String, String>, &str) {
        (
            &self.method,
            &self.path,
            &self.query,
            &self.headers,
            &self.body,
        )
    }
}

/// Splits the raw text of one request into [`ParsedRequest`] (the target's
/// query is left out of `path`; a missing target is `/`).
pub fn parse_request(raw: &str) -> ParsedRequest {
    let mut lines = raw.lines();
    let head = lines.next().unwrap_or_default();
    let mut parts = head.split_whitespace();
    let method = parts.next().unwrap_or_default().to_owned();
    let target = parts.next().unwrap_or("/");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let headers = lines
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.split_once(':'))
        .map(|(key, value)| (key.trim().to_ascii_lowercase(), value.trim().to_owned()))
        .collect();
    let body_start = raw.find("\r\n\r\n").map_or(0, |index| index + 4);
    ParsedRequest {
        method,
        path: path.to_owned(),
        query: query.to_owned(),
        headers,
        body: raw[body_start.min(raw.len())..].to_owned(),
    }
}

/// The loopback `redirectUri` and the expected `state` carried by the browser
/// URL of a Cloud login (the state is never empty).
pub fn callback_parts(browser_url: &str) -> (String, String) {
    let parsed = url::Url::parse(browser_url).unwrap();
    let param = |name: &str| {
        parsed
            .query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.to_string())
            .unwrap()
    };
    let (redirect, expected) = (param("redirectUri"), param("state"));
    assert!(!expected.is_empty());
    (redirect, expected)
}

/// A running stub. Routes can be added while it serves; stop it with
/// [`RouteStub::task`] (`abort`) or by dropping the runtime.
pub struct RouteStub {
    /// `http://127.0.0.1:<port>`, known only after binding, so metadata that embeds it is registered afterwards.
    pub base: String,
    pub routes: Routes,
    pub task: JoinHandle<()>,
}

impl RouteStub {
    pub async fn start() -> Self {
        let routes: Routes = Arc::default();
        let serving = routes.clone();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                let routes = serving.clone();
                tokio::spawn(async move {
                    let mut buffer = vec![0u8; 8192];
                    let Ok(read) = socket.read(&mut buffer).await else {
                        return;
                    };
                    let request = String::from_utf8_lossy(&buffer[..read]);
                    let path = request
                        .lines()
                        .next()
                        .and_then(|line| line.split_whitespace().nth(1))
                        .unwrap_or("/");
                    let path = path.split('?').next().unwrap_or(path);
                    let (status, reason, body) = routes
                        .lock()
                        .ok()
                        .and_then(|routes| routes.get(path).cloned())
                        .map_or_else(
                            || (404, "Not Found", b"not found".to_vec()),
                            |body| (200, "OK", body),
                        );
                    let header = format!(
                        "HTTP/1.1 {status} {reason}\r\ncontent-type: application/octet-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = socket.write_all(header.as_bytes()).await;
                    let _ = socket.write_all(&body).await;
                });
            }
        });
        Self { base, routes, task }
    }

    /// Registers `body` under `path` (a leading `/`, no query).
    pub fn route(&self, path: &str, body: impl Into<Vec<u8>>) {
        self.routes
            .lock()
            .unwrap()
            .insert(path.to_owned(), body.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn get(base: &str, path: &str) -> String {
        let address = base.trim_start_matches("http://");
        let mut socket = tokio::net::TcpStream::connect(address).await.unwrap();
        socket
            .write_all(format!("GET {path} HTTP/1.1\r\nhost: x\r\n\r\n").as_bytes())
            .await
            .unwrap();
        let mut out = String::new();
        socket.read_to_string(&mut out).await.unwrap();
        out
    }

    #[tokio::test]
    async fn serves_registered_routes_ignoring_the_query_and_404s_the_rest() {
        let stub = RouteStub::start().await;
        stub.route("/a.tgz", b"payload".to_vec());
        let hit = get(&stub.base, "/a.tgz?cache=1").await;
        assert!(hit.starts_with("HTTP/1.1 200 OK"), "{hit}");
        assert!(hit.ends_with("payload"), "{hit}");
        let miss = get(&stub.base, "/missing").await;
        assert!(miss.starts_with("HTTP/1.1 404 Not Found"), "{miss}");
        stub.task.abort();
    }
}
