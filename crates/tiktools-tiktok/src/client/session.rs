//! Cookie parsing and guest bootstrap without buffering the response body.
use super::config::default_preset;
use crate::{retry, TikTokError};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::sync::Mutex;

#[derive(Clone, Debug)]
pub(in super::super) struct SessionIdentity {
    cookies: ttl_sign_core::CookieJar,
    guest_generation: Option<u64>,
}

impl SessionIdentity {
    pub(in super::super) fn cookies(&self) -> &ttl_sign_core::CookieJar {
        &self.cookies
    }

    pub(in super::super) fn cookie_string(&self) -> String {
        self.cookies.to_cookie_string()
    }

    pub(in super::super) fn guest_generation(&self) -> Option<u64> {
        self.guest_generation
    }
}

#[derive(Debug)]
struct GuestSession {
    cookies: ttl_sign_core::CookieJar,
    generation: u64,
}

/// Client-wide reusable anonymous identity. Bootstrap is single-flight and
/// replacement is generation-based, so concurrent rooms never stampede TikTok
/// and a refresh requested for an already-replaced generation is a no-op.
#[derive(Clone)]
pub(in super::super) struct SessionStore {
    inner: Arc<SessionStoreInner>,
}

type BootstrapFuture =
    Pin<Box<dyn Future<Output = Result<ttl_sign_core::CookieJar, TikTokError>> + Send>>;
type BootstrapFn = Arc<dyn Fn() -> BootstrapFuture + Send + Sync>;

struct SessionStoreInner {
    current: RwLock<Option<GuestSession>>,
    refresh_lock: Mutex<()>,
    bootstrap: BootstrapFn,
}

impl Default for SessionStore {
    fn default() -> Self {
        Self::with_bootstrap(Arc::new(|| Box::pin(bootstrap_guest_session())))
    }
}

impl SessionStore {
    fn with_bootstrap(bootstrap: BootstrapFn) -> Self {
        Self {
            inner: Arc::new(SessionStoreInner {
                current: RwLock::new(None),
                refresh_lock: Mutex::new(()),
                bootstrap,
            }),
        }
    }

    pub(in super::super) async fn current_or_bootstrap(
        &self,
    ) -> Result<SessionIdentity, TikTokError> {
        if let Some(current) = self.current()? {
            return Ok(current);
        }
        let _guard = self.inner.refresh_lock.lock().await;
        if let Some(current) = self.current()? {
            return Ok(current);
        }
        self.bootstrap_and_store().await
    }

    /// Refreshes only the exact generation observed by the caller. If another
    /// operation already replaced it, reuse that replacement instead of
    /// issuing another guest bootstrap.
    pub(in super::super) async fn refresh_guest(
        &self,
        generation: u64,
    ) -> Result<SessionIdentity, TikTokError> {
        let _guard = self.inner.refresh_lock.lock().await;
        if let Some(current) = self.current()? {
            if current.guest_generation != Some(generation) {
                return Ok(current);
            }
        }
        self.bootstrap_and_store().await
    }

    fn current(&self) -> Result<Option<SessionIdentity>, TikTokError> {
        let current = self
            .inner
            .current
            .read()
            .map_err(|_| TikTokError::Task("guest session state is poisoned".to_owned()))?;
        Ok(current.as_ref().map(|session| SessionIdentity {
            cookies: session.cookies.clone(),
            guest_generation: Some(session.generation),
        }))
    }

    async fn bootstrap_and_store(&self) -> Result<SessionIdentity, TikTokError> {
        let cookies = (self.inner.bootstrap)().await?;
        let mut current = self
            .inner
            .current
            .write()
            .map_err(|_| TikTokError::Task("guest session state is poisoned".to_owned()))?;
        let generation = current
            .as_ref()
            .map_or(1, |session| session.generation.saturating_add(1));
        *current = Some(GuestSession {
            cookies: cookies.clone(),
            generation,
        });
        Ok(SessionIdentity {
            cookies,
            guest_generation: Some(generation),
        })
    }
}

pub(in super::super) async fn resolve_session(
    raw: &str,
    store: &SessionStore,
) -> Result<SessionIdentity, TikTokError> {
    let raw = raw.trim();
    if !raw.is_empty() {
        let jar = ttl_sign_core::CookieJar::parse(raw);
        if !jar.is_empty() {
            return Ok(SessionIdentity {
                cookies: jar,
                guest_generation: None,
            });
        }
    }
    store.current_or_bootstrap().await
}

pub(in super::super) async fn bootstrap_guest_session(
) -> Result<ttl_sign_core::CookieJar, TikTokError> {
    let response = tiktools_plugin_sdk::http::client_builder()
        .map_err(TikTokError::Discovery)?
        .user_agent(default_preset().user_agent())
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|error| TikTokError::RetryableTransport(error.to_string()))?
        .get("https://www.tiktok.com/live")
        .header("accept-language", "en-US,en;q=0.9")
        .send()
        .await
        .map_err(|error| TikTokError::RetryableTransport(error.to_string()))?;
    let status = response.status();
    if status.as_u16() == 429 {
        return Err(TikTokError::RateLimited {
            retry_after: retry::retry_after(
                response.headers().get(reqwest::header::RETRY_AFTER),
                std::time::SystemTime::now(),
            ),
        });
    }
    let mut cookies = Vec::new();
    for value in response.headers().get_all(reqwest::header::SET_COOKIE) {
        if let Ok(value) = value.to_str() {
            if let Some(pair) = value.split(';').next() {
                cookies.push(pair.to_owned());
            }
        }
    }
    // The bootstrap response body is not used. Dropping the response avoids
    // buffering an attacker-controlled document merely to collect cookies.
    drop(response);
    if status.is_server_error() {
        return Err(TikTokError::RetryableTransport(format!(
            "guest bootstrap returned HTTP {}",
            status.as_u16()
        )));
    }
    if !status.is_success() {
        return Err(TikTokError::Discovery(format!(
            "guest bootstrap returned HTTP {}",
            status.as_u16()
        )));
    }
    let header = cookies.join("; ");
    let jar = ttl_sign_core::CookieJar::parse(&header);
    if jar.get("ttwid").is_none() || jar.is_empty() {
        return Err(TikTokError::EmptySession);
    }
    Ok(jar)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn store_with_counter(counter: Arc<AtomicUsize>) -> SessionStore {
        SessionStore::with_bootstrap(Arc::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
            Box::pin(async move {
                tokio::task::yield_now().await;
                Ok(ttl_sign_core::CookieJar::parse(
                    "ttwid=guest; tt_webid_v2=1",
                ))
            })
        }))
    }

    #[tokio::test]
    async fn guest_bootstrap_is_reused_and_single_flight() {
        let counter = Arc::new(AtomicUsize::new(0));
        let store = store_with_counter(counter.clone());
        let mut tasks = Vec::new();
        for _ in 0..8 {
            let store = store.clone();
            tasks.push(tokio::spawn(
                async move { store.current_or_bootstrap().await },
            ));
        }
        for task in tasks {
            let identity = task.await.unwrap().unwrap();
            assert_eq!(identity.guest_generation(), Some(1));
        }
        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn refresh_replaces_once_and_ignores_obsolete_generations() {
        let counter = Arc::new(AtomicUsize::new(0));
        let store = store_with_counter(counter.clone());
        let initial = store.current_or_bootstrap().await.unwrap();
        let initial_generation = initial.guest_generation().unwrap();
        let mut tasks = Vec::new();
        for _ in 0..4 {
            let store = store.clone();
            tasks.push(tokio::spawn(async move {
                store.refresh_guest(initial_generation).await
            }));
        }
        for task in tasks {
            assert_eq!(task.await.unwrap().unwrap().guest_generation(), Some(2));
        }
        assert_eq!(counter.load(Ordering::SeqCst), 2);
        let current = store.refresh_guest(initial_generation).await.unwrap();
        assert_eq!(current.guest_generation(), Some(2));
        assert_eq!(counter.load(Ordering::SeqCst), 2);
    }
}
