use super::*;

#[cfg(unix)]
#[test]
fn sidecar_publish_ignores_old_fixed_temp_symlink_and_preserves_old_file_on_failure() {
    use std::os::unix::fs::symlink;
    let dir = std::env::temp_dir().join(format!(
        "tiktools-auth-publish-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("account.json");
    let victim = dir.join("victim");
    std::fs::write(&path, b"old sidecar").unwrap();
    std::fs::write(&victim, b"untouched").unwrap();
    symlink(&victim, path.with_extension("json.tmp")).unwrap();
    assert!(
        write_account_sidecar(&path, b"new sidecar", || Err(std::io::Error::other(
            "injected failure"
        )))
        .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), b"old sidecar");
    assert_eq!(std::fs::read(&victim).unwrap(), b"untouched");
    write_account_sidecar(&path, b"new sidecar", || Ok(())).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"new sidecar");
    assert_eq!(std::fs::read(&victim).unwrap(), b"untouched");
    let _ = std::fs::remove_dir_all(dir);
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unsafe_or_oversized_sidecar_cannot_block_offline_identity_or_logout() {
    use std::os::unix::{ffi::OsStrExt, fs::symlink};
    let dir = std::env::temp_dir().join(format!(
        "tiktools-auth-sidecar-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("account.json");
    let target = dir.join("target.json");
    std::fs::write(
        &target,
        br#"{"origin":"http://127.0.0.1:8471","account_id":"alice"}"#,
    )
    .unwrap();
    let auth = CloudAuth::new(
        Some("http://127.0.0.1:8471".into()),
        path.clone(),
        Arc::new(MemoryTokenStore::new()),
    );
    symlink(&target, &path).unwrap();
    assert!(auth.try_sync_identity().unwrap().is_none());
    std::fs::remove_file(&path).unwrap();
    std::fs::write(&path, vec![b'x'; MAX_ACCOUNT_SIDECAR_BYTES as usize + 1]).unwrap();
    assert!(auth.try_sync_identity().unwrap().is_none());
    std::fs::remove_file(&path).unwrap();
    let cpath = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(cpath.as_ptr(), 0o600) }, 0);
    let worker_auth = auth.clone();
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let identity = worker_auth.with_sync_identity_permit(|identity| identity);
        let _ = done_tx.send(identity);
    });
    assert!(done_rx
        .recv_timeout(Duration::from_secs(2))
        .unwrap()
        .unwrap()
        .is_none());
    tokio::time::timeout(Duration::from_secs(2), auth.logout())
        .await
        .unwrap()
        .unwrap();
    assert!(!path.exists());
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn remembered_identity_permit_releases_mutex_and_fences_logout() {
    let path = std::env::temp_dir().join(format!(
        "tiktools-auth-identity-permit-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::write(
        &path,
        br#"{"origin":"http://127.0.0.1:8471","account_id":"alice"}"#,
    )
    .unwrap();
    let auth = CloudAuth::new(
        Some("http://127.0.0.1:8471".into()),
        path.clone(),
        Arc::new(MemoryTokenStore::new()),
    );
    let (entered_tx, entered_rx) = tokio::sync::oneshot::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    let worker_auth = auth.clone();
    let worker = std::thread::spawn(move || {
        worker_auth
            .with_sync_identity_permit(|identity| {
                assert_eq!(
                    identity,
                    Some(("http://127.0.0.1:8471".into(), "alice".into()))
                );
                assert!(
                    worker_auth.inner.try_lock().is_ok(),
                    "account mutex held during callback"
                );
                assert!(worker_auth.identity_gate.try_write().is_err());
                entered_tx.send(()).unwrap();
                release_rx.recv().unwrap();
            })
            .unwrap();
    });
    entered_rx.await.unwrap();
    let logout_auth = auth.clone();
    let mut logout = tokio::spawn(async move { logout_auth.logout().await });
    assert!(
        tokio::time::timeout(std::time::Duration::from_millis(50), &mut logout)
            .await
            .is_err()
    );
    assert!(auth.with_sync_identity_permit(|_| ()).is_err());
    release_tx.send(()).unwrap();
    worker.join().unwrap();
    logout.await.unwrap().unwrap();
    assert!(matches!(
        auth.with_sync_identity_permit(|identity| identity),
        Ok(None)
    ));
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn contended_account_is_distinct_from_signed_out() {
    let auth = CloudAuth::new(
        None,
        PathBuf::from("unused-test-sidecar"),
        Arc::new(MemoryTokenStore::new()),
    );
    assert!(matches!(auth.try_session_snapshot(), Ok(None)));
    let locked = auth.inner.lock().await;
    assert!(matches!(auth.try_session_snapshot(), Err(SessionBusy)));
    drop(locked);
    assert!(matches!(auth.try_session_snapshot(), Ok(None)));
}

fn configured() -> CloudAuth {
    CloudAuth::new(
        Some("http://127.0.0.1:8471".into()),
        PathBuf::from("unused-test-sidecar"),
        Arc::new(MemoryTokenStore::new()),
    )
}

#[tokio::test]
async fn local_read_waits_for_mutex_but_rejects_pending_transition_and_same_account_replacement() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let mut request = Vec::new();
            while !request.windows(4).any(|bytes| bytes == b"\r\n\r\n") {
                let mut chunk = [0; 1024];
                let read = socket.read(&mut chunk).await.unwrap();
                assert!(read > 0, "test request ended before its headers");
                request.extend_from_slice(&chunk[..read]);
                assert!(
                    request.len() <= 8192,
                    "test request headers exceed the limit"
                );
            }
            let body = r#"{"id":"alice"}"#;
            socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes()).await.unwrap();
        }
    });
    let session = Arc::new(
        Session::connect_secret(&origin, "fake-token".to_owned().into())
            .await
            .unwrap(),
    );
    let auth = configured();
    auth.inner.lock().await.session = Some(session.clone());
    let locked = auth.inner.lock().await;
    let read = auth.with_current_session_read(&session, || 7);
    tokio::pin!(read);
    assert!(tokio::time::timeout(Duration::from_millis(10), &mut read)
        .await
        .is_err());
    drop(locked);
    assert_eq!(read.await.unwrap(), 7);
    let pending = TransitionGuard::begin(&auth.transitions);
    assert!(auth
        .with_current_session_read(&session, || panic!("transition exposed cached values"))
        .await
        .is_err());
    drop(pending);
    let replacement = Arc::new(
        Session::connect_secret(&origin, "fake-token".to_owned().into())
            .await
            .unwrap(),
    );
    auth.inner.lock().await.session = Some(replacement.clone());
    assert!(auth
        .with_current_session_read(&session, || panic!("old session exposed cached values"))
        .await
        .is_err());
    assert_eq!(
        auth.with_current_session_read(&replacement, || 9)
            .await
            .unwrap(),
        9
    );
    auth.inner.lock().await.session = None;
    assert!(auth
        .with_current_session_read(&replacement, || panic!(
            "signed-out read exposed cached values"
        ))
        .await
        .is_err());
    server.abort();
}

#[tokio::test]
async fn observer_follows_restore_and_aborted_completion_across_clones() {
    let auth = configured();
    let transitions = auth.transitions.clone();
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let wake = Arc::new(tokio::sync::Notify::new());
    let observer_seen = seen.clone();
    let observer_wake = wake.clone();
    let auth = auth.with_context_observer(Arc::new(move || {
        observer_seen
            .lock()
            .unwrap()
            .push(transitions.load(Ordering::SeqCst));
        observer_wake.notify_one();
    }));
    assert!(matches!(
        auth.clone().restore().await,
        Err(AuthError::NoSavedSession)
    ));
    assert_eq!(*seen.lock().unwrap(), vec![1, 0]);
    seen.lock().unwrap().clear();
    let id = auth.reserve_login().await.unwrap();
    auth.begin_login_for(Some(&id)).await.unwrap();
    let clone = auth.clone();
    let task = tokio::spawn(async move { clone.complete_login_for(Some(&id)).await });
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if !seen.lock().unwrap().is_empty() {
                break;
            }
            wake.notified().await;
        }
    })
    .await
    .unwrap();
    task.abort();
    let _ = task.await;
    assert_eq!(*seen.lock().unwrap(), vec![1, 0]);
}

#[tokio::test]
async fn login_reservations_are_independent_and_stale_cancel_does_not_stop_newer_login() {
    let auth = configured();
    let first = auth.reserve_login().await.unwrap();
    let second = auth.reserve_login().await.unwrap();
    assert_ne!(first, second);
    auth.cancel_login_for(Some(&first)).await.unwrap();
    assert!(matches!(
        auth.begin_login_for(Some(&first)).await,
        Err(AuthError::Cancelled)
    ));
    auth.begin_login_for(Some(&second)).await.unwrap();
    auth.cancel_login_for(Some(&first)).await.unwrap();
    assert!(matches!(
        auth.complete_login_for(Some(&first)).await,
        Err(AuthError::Cancelled)
    ));
    assert!(matches!(
        auth.cancel_login().await,
        Err(AuthError::AlreadyInProgress)
    ));
    assert!(login_waiting(&*auth.inner.lock().await));
    auth.cancel_login_for(Some(&second)).await.unwrap();
    assert!(!login_waiting(&*auth.inner.lock().await));
}

#[tokio::test]
async fn cancel_during_begin_fences_late_callback_installation() {
    let auth = configured();
    let id = auth.reserve_login().await.unwrap();
    let (entered_tx, entered_rx) = oneshot::channel();
    let (release_tx, release_rx) = oneshot::channel();
    let other = auth.clone();
    let attempt_id = id.clone();
    let task = tokio::spawn(async move {
        other
            .begin_login_after(Some(&attempt_id), async move {
                let _ = entered_tx.send(());
                let _ = release_rx.await;
            })
            .await
    });
    entered_rx.await.unwrap();
    auth.cancel_login_for(Some(&id)).await.unwrap();
    release_tx.send(()).unwrap();
    assert!(matches!(task.await.unwrap(), Err(AuthError::Cancelled)));
    assert!(!login_waiting(&*auth.inner.lock().await));
    auth.begin_login().await.unwrap();
    auth.cancel_login().await.unwrap();
}

#[tokio::test]
async fn aborted_begin_does_not_block_an_independent_login() {
    let auth = configured();
    let id = auth.reserve_login().await.unwrap();
    let (entered_tx, entered_rx) = oneshot::channel();
    let (_release_tx, release_rx) = oneshot::channel::<()>();
    let other = auth.clone();
    let task = tokio::spawn(async move {
        other
            .begin_login_after(Some(&id), async move {
                let _ = entered_tx.send(());
                let _ = release_rx.await;
            })
            .await
    });
    entered_rx.await.unwrap();
    task.abort();
    let _ = task.await;
    let next = auth.reserve_login().await.unwrap();
    auth.begin_login_for(Some(&next)).await.unwrap();
    auth.cancel_login_for(Some(&next)).await.unwrap();
}

#[tokio::test]
async fn aborted_complete_releases_the_active_operation() {
    let auth = configured();
    let id = auth.reserve_login().await.unwrap();
    auth.begin_login_for(Some(&id)).await.unwrap();
    let other = auth.clone();
    let task_id = id.clone();
    let task = tokio::spawn(async move { other.complete_login_for(Some(&task_id)).await });
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if auth.inner.lock().await.pending.is_none() {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    task.abort();
    let _ = task.await;
    let status = auth.status().await;
    assert_eq!(status.state, AccountState::SignedOut);
    assert_eq!(status.login_operation_id, None);
    let next = auth.reserve_login().await.unwrap();
    auth.begin_login_for(Some(&next)).await.unwrap();
    auth.cancel_login_for(Some(&next)).await.unwrap();
}

#[tokio::test]
async fn status_keeps_operation_visible_while_completion_persists() {
    let auth = configured();
    let id = auth.reserve_login().await.unwrap();
    auth.begin_login_for(Some(&id)).await.unwrap();
    // Model the part of completion after the callback receiver was
    // consumed but before its transition/persistence has finished.
    let live = TransitionGuard::begin(&auth.transitions);
    {
        let mut inner = auth.inner.lock().await;
        let pending = inner.pending.take().unwrap();
        drop(pending);
    }
    let status = auth.status().await;
    assert_eq!(status.state, AccountState::SigningIn);
    assert_eq!(status.login_operation_id.as_deref(), Some(id.as_str()));
    assert!(matches!(
        auth.reserve_login().await,
        Err(AuthError::AlreadyInProgress)
    ));
    auth.cancel_login_for(Some(&id)).await.unwrap();
    drop(live);
    assert_eq!(auth.status().await.state, AccountState::SignedOut);
}

#[tokio::test]
async fn observed_cancel_fences_a_completion_that_keeps_running() {
    let auth = configured();
    let id = auth.reserve_login().await.unwrap();
    auth.begin_login_for(Some(&id)).await.unwrap();
    let other = auth.clone();
    let complete_id = id.clone();
    let task = tokio::spawn(async move { other.complete_login_for(Some(&complete_id)).await });
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if auth.inner.lock().await.pending.is_none() {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    let observed = auth.status().await.login_operation_id.unwrap();
    assert_eq!(observed, id);
    auth.cancel_login_for(Some(&observed)).await.unwrap();
    assert!(task.await.unwrap().is_err());
    let next = auth.reserve_login().await.unwrap();
    auth.begin_login_for(Some(&next)).await.unwrap();
    auth.cancel_login_for(Some(&observed)).await.unwrap();
    assert_eq!(
        auth.status().await.login_operation_id.as_deref(),
        Some(next.as_str())
    );
    auth.cancel_login_for(Some(&next)).await.unwrap();
}

#[tokio::test]
async fn observed_legacy_login_id_cannot_cancel_a_later_correlated_attempt() {
    let auth = configured();
    auth.begin_login().await.unwrap();
    let old = auth.status().await.login_operation_id.unwrap();
    auth.cancel_login().await.unwrap();
    let next = auth.reserve_login().await.unwrap();
    auth.begin_login_for(Some(&next)).await.unwrap();
    auth.cancel_login_for(Some(&old)).await.unwrap();
    assert_eq!(
        auth.status().await.login_operation_id.as_deref(),
        Some(next.as_str())
    );
    assert!(matches!(
        auth.cancel_login().await,
        Err(AuthError::AlreadyInProgress)
    ));
    auth.cancel_login_for(Some(&next)).await.unwrap();
}

#[tokio::test]
async fn lost_reservations_are_bounded_and_expire_without_starting_login() {
    let auth = configured();
    let mut first = String::new();
    for index in 0..MAX_LOGIN_RESERVATIONS {
        let id = auth.reserve_login().await.unwrap();
        if index == 0 {
            first = id;
        }
    }
    assert!(matches!(
        auth.reserve_login().await,
        Err(AuthError::Failed(_))
    ));
    assert!(!login_waiting(&*auth.inner.lock().await));
    {
        let mut inner = auth.inner.lock().await;
        for expiry in inner.login_reservations.values_mut() {
            *expiry = Instant::now();
        }
    }
    let next = auth.reserve_login().await.unwrap();
    assert!(matches!(
        auth.begin_login_for(Some(&first)).await,
        Err(AuthError::Cancelled)
    ));
    auth.begin_login_for(Some(&next)).await.unwrap();
    auth.cancel_login_for(Some(&next)).await.unwrap();
}
