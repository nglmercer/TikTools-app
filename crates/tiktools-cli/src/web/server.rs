use super::{
    asset, get, header, is_host_resource_path, join_link, middleware, mint_pairing,
    multi_session_enabled, pair, pair_script, pairing_file, post, publish_pairing_code,
    publish_reset_token, renew_pairing, reset_file, reset_session, secret, session_touch, upgrade,
    App, Arc, Auth, ControlClient, DefaultBodyLimit, HeaderValue, Instant, IntoResponse, Mutex,
    Next, PathBuf, Request, Response, Router, Semaphore, State, StatusCode,
    LOCAL_WEB_PLUGIN_CONTENT_SECURITY_POLICY, MAX_SESSIONS, PAIRING_TTL_SECS, SESSION_RESET_PATH,
};

pub(super) async fn start(
    assets: PathBuf,
    port: u16,
    join_origin: Option<String>,
    multi_session: bool,
) -> Result<(), String> {
    let root = tokio::fs::canonicalize(assets)
        .await
        .map_err(|error| error.to_string())?;
    if !root.join("index.html").is_file() {
        return Err("assets must contain index.html".into());
    }
    let _probe = ControlClient::connect()
        .await
        .map_err(|_| "host_unavailable: start tiktools host --ipc first")?;
    let listener = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port))
        .await
        .map_err(|error| error.to_string())?;
    let bound_port = listener
        .local_addr()
        .map_err(|error| error.to_string())?
        .port();
    let authority = format!("127.0.0.1:{bound_port}");
    let origin = format!("http://{authority}");
    let pairing = mint_pairing()?;
    // Key the readout by the bound port: with `--port 0` the requested
    // port is not where `web --print-code --port N` will look.
    let pairing_path = pairing_file(bound_port);
    publish_pairing_code(&pairing_path, &pairing);
    let reset_path = reset_file(bound_port);
    let reset_token = secret();
    if let Err(error) = publish_reset_token(&reset_path, &reset_token) {
        eprintln!("warning: could not publish reset token for `web --reset-session`: {error}");
    }
    let join_base = join_origin.unwrap_or_else(|| origin.clone());
    eprintln!(
        "TikTools local browser: {origin}\nOne-use pairing code (valid {} minutes): {pairing}\nOne-click join: {} (same one-use code, valid {} minutes)",
        PAIRING_TTL_SECS / 60,
        join_link(&join_base, &pairing),
        PAIRING_TTL_SECS / 60
    );
    let multi_session = multi_session_enabled(multi_session);
    if multi_session {
        eprintln!("Multiple browsers enabled (up to {MAX_SESSIONS}); reset revokes all of them.");
    }
    let state = Arc::new(App {
        root,
        asset_token: secret(),
        origin,
        authority,
        join_base,
        pairing_file: pairing_path.clone(),
        reset_file: reset_path.clone(),
        reset_token: Mutex::new(reset_token),
        multi_session,
        auth: Mutex::new(Auth {
            pairing: Some(pairing),
            issued: Instant::now(),
            sessions: Vec::new(),
            attempts: 0,
            renewed_at: None,
        }),
        clients: Arc::new(Semaphore::new(8)),
        stopping: tokio::sync::watch::channel(false).0,
    });
    let shutdown_state = state.clone();
    let pairing_path_for_shutdown = pairing_path;
    let reset_path_for_shutdown = reset_path;
    let router = Router::new()
        .route("/__local/pair", post(pair))
        .route("/__local/pair/renew", post(renew_pairing))
        .route(SESSION_RESET_PATH, post(reset_session))
        .route("/__local/session/touch", post(session_touch))
        .route("/__local/pair.js", get(pair_script))
        .route("/__local/ws", get(upgrade))
        .fallback(get(asset))
        .layer(DefaultBodyLimit::max(4096))
        .layer(middleware::from_fn_with_state(state.clone(), boundary))
        .with_state(state);
    let result = axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            #[cfg(unix)]
            {
                if let Ok(mut signal) =
                    tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                {
                    tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = signal.recv() => {} }
                    let _ = shutdown_state.stopping.send(true);
                    return;
                }
            }
            let _ = tokio::signal::ctrl_c().await;
            let _ = shutdown_state.stopping.send(true);
        })
        .await
        .map_err(|error| error.to_string());
    // Best-effort readout cleanup. A stale file is harmless: the readers still
    // check adapter liveness (and the pairing TTL).
    let _ = std::fs::remove_file(&pairing_path_for_shutdown);
    let _ = std::fs::remove_file(&reset_path_for_shutdown);
    result
}

async fn boundary(State(app): State<Arc<App>>, request: Request, next: Next) -> Response {
    if request
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        != Some(app.authority.as_str())
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let plugin_asset = request
        .uri()
        .path()
        .starts_with(&format!("/__plugins/{}/", app.asset_token))
        || is_host_resource_path(request.uri().path());
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    if plugin_asset {
        // Sandboxed plugin frames have an opaque origin; like the desktop
        // asset server, answer '*' so strict engines do not CORS-reject
        // same-host subresources. The asset token prefix remains the guard.
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_ORIGIN,
            HeaderValue::from_static("*"),
        );
        // Plugin responses own their transport-specific CSP. Do not overwrite
        // it here: the generic adapter policy both lacks the opaque-frame
        // loopback sources and can impose a stricter sandbox than the iframe.
        if !headers.contains_key(header::CONTENT_SECURITY_POLICY) {
            headers.insert(
                header::CONTENT_SECURITY_POLICY,
                HeaderValue::from_static(LOCAL_WEB_PLUGIN_CONTENT_SECURITY_POLICY),
            );
        }
    } else {
        headers.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; connect-src 'self'; img-src 'self' data: https:; frame-ancestors 'self'; base-uri 'none'; form-action 'self'"));
    }
    response
}
