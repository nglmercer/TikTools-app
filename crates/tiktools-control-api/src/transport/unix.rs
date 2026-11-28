//! Local IPC over a Unix domain socket.

use super::server::serve_stream;
use super::{IPC_NAME, SHUTDOWN_POLL};
use crate::ControlApi;
use std::sync::Arc;

#[cfg(unix)]
pub(crate) fn ipc_socket_path() -> std::path::PathBuf {
    tiktools_core::paths::AppPaths::from_environment()
        .root
        .join(format!("{IPC_NAME}.sock"))
}

/// Binds the control socket so it is never reachable with looser permissions.
///
/// A socket created by `bind` takes its mode from the umask, so binding to
/// the final path and calling `chmod` afterwards leaves a window in which
/// another local user can connect. Instead the socket is bound under a
/// private temporary name, restricted to `0600`, and only then renamed into
/// place. A failure at any step aborts startup rather than serving an open
/// socket.
#[cfg(unix)]
async fn bind_private(path: &std::path::Path) -> std::io::Result<tokio::net::UnixListener> {
    use std::os::unix::fs::PermissionsExt;

    let mut staging = path.as_os_str().to_owned();
    staging.push(format!(".{}.tmp", std::process::id()));
    let staging = std::path::PathBuf::from(staging);
    let _ = tokio::fs::remove_file(&staging).await;
    let listener = tokio::net::UnixListener::bind(&staging)?;
    let restricted = async {
        tokio::fs::set_permissions(&staging, std::fs::Permissions::from_mode(0o600)).await?;
        // `rename` over an existing socket would silently replace a foreign
        // owner, so keep the `AddrInUse` contract of a direct bind.
        if tokio::fs::try_exists(path).await.unwrap_or(false) {
            return Err(std::io::Error::from(std::io::ErrorKind::AddrInUse));
        }
        tokio::fs::rename(&staging, path).await
    }
    .await;
    if let Err(error) = restricted {
        let _ = tokio::fs::remove_file(&staging).await;
        return Err(error);
    }
    Ok(listener)
}

#[cfg(unix)]
pub(crate) async fn run_ipc_unix_with_ready<F>(
    api: Arc<ControlApi>,
    on_ready: F,
) -> std::io::Result<()>
where
    F: FnOnce() + Send,
{
    let path = ipc_socket_path();
    if tokio::fs::try_exists(&path).await.unwrap_or(false) {
        // The ownership lock is already held here (acquired before this
        // function runs), so a live owner cannot exist: a connect probe
        // distinguishes its stale socket (unlink) from a foreign bind,
        // which still fails below with `AddrInUse`.
        if tokio::net::UnixStream::connect(&path).await.is_err() {
            let _ = tokio::fs::remove_file(&path).await;
        }
    }
    let listener = bind_private(&path).await?;
    tracing::info!(path = %path.display(), "control IPC listening");
    on_ready();
    loop {
        if api.core().is_shutdown() {
            let _ = std::fs::remove_file(&path);
            return Ok(());
        }
        tokio::select! {
            result = listener.accept() => {
                let (stream, _) = result?;
                let api = Arc::clone(&api);
                tokio::spawn(async move {
                    let (read, write) = stream.into_split();
                    if let Err(error) =
                        serve_stream(&api, tokio::io::BufReader::new(read), write, true).await
                    {
                        tracing::debug!(%error, "control IPC connection ended");
                    }
                });
            }
            // Wake periodically so `system.shutdown` stops the listener
            // even while no client is connecting.
            _ = tokio::time::sleep(SHUTDOWN_POLL) => {}
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::bind_private;
    use std::os::unix::fs::PermissionsExt;

    fn scratch_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("tiktools-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    #[tokio::test]
    async fn binds_the_control_socket_owner_only_without_leaving_staging_files() {
        // Arrange
        let dir = scratch_dir("socket-mode");
        let path = dir.join("control.sock");

        // Act
        let _listener = bind_private(&path).await.expect("bind");

        // Assert
        let mode = std::fs::metadata(&path)
            .expect("socket")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        let leftovers = std::fs::read_dir(&dir).expect("dir").count();
        assert_eq!(leftovers, 1, "only the final socket remains");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn refuses_to_replace_a_socket_that_is_already_bound() {
        // Arrange
        let dir = scratch_dir("socket-twice");
        let path = dir.join("control.sock");
        let _first = bind_private(&path).await.expect("first bind");

        // Act
        let second = bind_private(&path).await;

        // Assert
        let error = second.err().expect("second bind must fail");
        assert_eq!(error.kind(), std::io::ErrorKind::AddrInUse);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
