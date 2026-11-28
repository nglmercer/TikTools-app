//! A loopback HTTP origin for tests: it serves the bytes registered under a
//! path and answers `404` for everything else. One read per connection,
//! `connection: close` framing, query strings ignored. Dev-dependency only.

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};

/// Path (as sent by the client, without the query) to response body.
pub type Routes = Arc<Mutex<BTreeMap<String, Vec<u8>>>>;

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
