//! Helpers shared by the owner journal unit tests: a silent host emitter, the
//! app paths under one root and a core opened over them.
use crate::{
    collaboration::{
        hash_secret, Authorization, ClientKind, CollaborationService, Collect, Credentials, Grant,
        InviteCreate, Redeem,
    },
    paths::AppPaths,
    AppCore, HostEmitter, NoopMediaHost,
};
use std::{path::Path, sync::Arc};

pub struct Emitter;
impl HostEmitter for Emitter {
    fn emit(&self, _: crate::ipc::messages::HostMessage) {}
}

/// App paths for a throwaway root, with an absent built-in plugin directory.
pub fn paths(root: &Path) -> AppPaths {
    paths_with_dirs(root, "plugins", "absent")
}

/// App paths for a throwaway root with the installed plugins under `plugins`
/// and the built-in ones under `builtin`.
pub fn paths_with_dirs(root: &Path, plugins: &str, builtin: &str) -> AppPaths {
    AppPaths {
        data: root.join("data"),
        plugins: root.join(plugins),
        plugin_data: root.join("plugin-data"),
        builtin_plugins: root.join(builtin),
        development_plugins: None,
        logs: root.join("logs"),
        temp: root.join("temp"),
        root: root.into(),
    }
}

/// Throwaway app paths named after `prefix`, with the directories created.
/// The caller removes `paths.root` when the test is done.
pub fn temp_paths(prefix: &str) -> AppPaths {
    let root = std::env::temp_dir().join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let paths = paths(&root);
    paths.ensure_directories().expect("temp dirs");
    paths
}

/// A migrated database template under a fresh temp root named after `prefix`,
/// and a core opened over it. The fixture removes `paths.root` when it drops.
#[cfg(all(test, feature = "persistence"))]
pub fn materialized_core(prefix: &str) -> (AppPaths, Arc<AppCore>) {
    let root = std::env::temp_dir().join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        fastrand::u64(..)
    ));
    let paths = crate::db::test_templates::materialize(&root);
    let core = open_core(&paths);
    (paths, core)
}

/// A core opened over `paths`; reopening over the same paths simulates a restart.
pub fn open_core(paths: &AppPaths) -> Arc<AppCore> {
    Arc::new(AppCore::with_paths(
        Arc::new(Emitter),
        Arc::new(NoopMediaHost),
        paths.clone(),
    ))
}

/// Pairs a remote client holding `grant` and returns its live authorization.
/// Collaboration is switched on the first time; `exchange` is the fill
/// character of the 64-character exchange secret.
pub fn pair_authorization(
    core: &AppCore,
    grant: Grant,
    client_label: &str,
    exchange: char,
) -> Authorization {
    let service = core.collaboration().unwrap();
    let mut config = service.configuration().unwrap();
    if !config.enabled {
        config.enabled = true;
        config.advertised_origin = Some("http://127.0.0.1:8788".into());
        service.configure(config).unwrap();
    }
    pair_service(&service, grant, client_label, exchange)
}

/// A client paired through [`pair_client`]: its live authorization and the
/// credentials it was issued (principal and session ids, access token).
pub struct PairedClient {
    pub authorization: Authorization,
    pub credentials: Credentials,
}

/// Invites, redeems, approves and collects a client on an already enabled
/// collaboration `service`, as `peer` (the source recorded for the exchange).
pub fn pair_client(
    service: &CollaborationService,
    grant: Grant,
    client_label: &str,
    exchange: char,
    peer: &str,
) -> PairedClient {
    let invite = service.create_invitation(InviteCreate { grant }).unwrap();
    let exchange = exchange.to_string().repeat(64);
    let pending = service
        .redeem(
            Redeem {
                invite_id: invite.invite_id,
                secret: invite.secret,
                client_label: client_label.into(),
                client_kind: ClientKind::Agent,
                exchange_secret_hash: hash_secret(&exchange),
            },
            peer,
        )
        .unwrap();
    service.decide_request(&pending.request_id, true).unwrap();
    let credentials = service
        .collect(
            Collect {
                request_id: pending.request_id,
                exchange_secret: exchange,
            },
            peer,
        )
        .unwrap();
    let authorization = service
        .authenticate_live(&credentials.access_token, false, false)
        .unwrap();
    PairedClient {
        authorization,
        credentials,
    }
}

/// [`pair_client`] as `fixture`, returning only the authorization.
pub fn pair_service(
    service: &CollaborationService,
    grant: Grant,
    client_label: &str,
    exchange: char,
) -> Authorization {
    pair_client(service, grant, client_label, exchange, "fixture").authorization
}

/// The accessors every owner journal test fixture shares. The fixture has
/// `core: Option<Arc<AppCore>>` and `paths: AppPaths` fields; `reopen` drops
/// the core and opens a new one over the same data, as after a restart.
#[cfg(all(test, feature = "persistence"))]
macro_rules! owner_fixture_core_methods {
    () => {
        fn core(&self) -> &std::sync::Arc<crate::AppCore> {
            self.core.as_ref().unwrap()
        }
        fn db(&self) -> rusqlite::Connection {
            rusqlite::Connection::open(self.paths.automation_database()).unwrap()
        }
        fn reopen(&mut self) {
            drop(self.core.take());
            self.core = Some($crate::control::test_support::open_core(&self.paths));
        }
    };
}
#[cfg(all(test, feature = "persistence"))]
pub(crate) use owner_fixture_core_methods;

/// One parsed HTTP request: request line parts and the body as text.
pub struct HttpRequest {
    pub method: String,
    pub target: String,
    /// The request head (request line and headers), lowercased.
    pub headers: String,
    pub body: String,
}

/// Reads one complete HTTP request (head and `content-length` body) from
/// `socket`; `None` when the peer closes or errors first.
pub async fn read_http_request(socket: &mut tokio::net::TcpStream) -> Option<HttpRequest> {
    use tokio::io::AsyncReadExt;
    let mut bytes = Vec::new();
    let (head_end, length) = loop {
        let mut buf = [0u8; 8192];
        let n = socket.read(&mut buf).await.ok()?;
        if n == 0 {
            return None;
        }
        bytes.extend_from_slice(&buf[..n]);
        if let Some(at) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&bytes[..at]).to_ascii_lowercase();
            let length = head
                .lines()
                .find_map(|l| l.strip_prefix("content-length: "))
                .and_then(|v| v.trim().parse::<usize>().ok())
                .unwrap_or(0);
            break (at + 4, length);
        }
    };
    while bytes.len() < head_end + length {
        let mut buf = [0u8; 8192];
        match socket.read(&mut buf).await {
            Ok(n) if n > 0 => bytes.extend_from_slice(&buf[..n]),
            _ => return None,
        }
    }
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let mut first = text.lines().next().unwrap_or_default().split_whitespace();
    Some(HttpRequest {
        method: first.next().unwrap_or_default().to_owned(),
        target: first.next().unwrap_or_default().to_owned(),
        headers: text[..head_end].to_ascii_lowercase(),
        body: String::from_utf8_lossy(&bytes[head_end..]).into_owned(),
    })
}

/// Token stores for tests: memory-only, always holding one fixed token, and
/// accepting (and ignoring) writes.
#[cfg(all(test, feature = "cloud-auth"))]
macro_rules! fixed_token_store {
    ($name:ident, $token:literal) => {
        pub struct $name;
        impl tiktools_cloud_auth::TokenStore for $name {
            fn persistence(&self) -> tiktools_cloud_auth::Persistence {
                tiktools_cloud_auth::Persistence::MemoryOnly
            }
            fn load(
                &self,
                _: &str,
                _: &str,
            ) -> Result<Option<secrecy::SecretString>, tiktools_cloud_auth::TokenStoreError> {
                Ok(Some(secrecy::SecretString::from($token.to_owned())))
            }
            fn store(
                &self,
                _: &str,
                _: &str,
                _: &cloud_client::Session,
            ) -> Result<(), tiktools_cloud_auth::TokenStoreError> {
                Ok(())
            }
            fn delete(&self, _: &str, _: &str) -> Result<(), tiktools_cloud_auth::TokenStoreError> {
                Ok(())
            }
        }
    };
}
#[cfg(all(test, feature = "cloud-auth"))]
fixed_token_store!(FixtureTokenStore, "fixture-token");
#[cfg(all(test, feature = "cloud-auth"))]
fixed_token_store!(TestTokenStore, "test-token");

/// `revision` and `count` accessors the adoption and approval fixtures share:
/// the current revision of an automation record, and a table's row count in
/// the automation database.
#[cfg(all(test, feature = "persistence"))]
macro_rules! owner_fixture_ledger_methods {
    () => {
        fn revision(&self, kind: AutomationKind, id: &str) -> String {
            self.core()
                .automation_get_versioned(kind, id)
                .unwrap()
                .resource_versions[0]
                .revision
                .clone()
        }
        fn count(&self, table: &str) -> i64 {
            self.db()
                .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
                .unwrap()
        }
    };
}
#[cfg(all(test, feature = "persistence"))]
pub(crate) use owner_fixture_ledger_methods;

/// Row counts of the three control-command tables, in the order
/// `control_commands`, `control_command_outbox`, `control_resource_outbox`.
#[cfg(all(test, feature = "persistence"))]
pub fn control_table_counts(db: &rusqlite::Connection) -> (i64, i64, i64) {
    let count = |table: &str| -> i64 {
        db.query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap()
    };
    (
        count("control_commands"),
        count("control_command_outbox"),
        count("control_resource_outbox"),
    )
}

/// A ranking over `custom.score` values (weight 1, top 10) for `creator` in
/// `room`.
pub fn score_ranking(
    id: String,
    creator: &str,
    room: &str,
) -> tiktools_aggregation::model::Definition {
    use tiktools_aggregation::model::{Definition, SourceRule};
    Definition {
        schema_version: 1,
        id,
        creator_id: creator.into(),
        room_id: room.into(),
        group_by: Default::default(),
        window: Default::default(),
        user_limits: None,
        capacity: 10,
        limit: 10,
        sources: vec![SourceRule {
            source: "custom.score".into(),
            metric: "value".into(),
            weight: 1,
            enabled: true,
            gift_multipliers: Default::default(),
        }],
    }
}
