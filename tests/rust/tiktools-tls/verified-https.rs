#![cfg(any(feature = "aws-lc-rs", feature = "ring"))]

use std::io::{self, BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use rcgen::{BasicConstraints, CertificateParams, CertifiedIssuer, IsCa, KeyPair};
use reqwest::{redirect::Policy, Certificate, Client, StatusCode};
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{AlertDescription, ServerConfig, ServerConnection, Stream};

const HOST: &str = "tiktools.test";
const WRONG_HOST: &str = "other.test";
const TIMEOUT: Duration = Duration::from_secs(4);
const BODY: &str = "tiktools-tls-ok";

fn fixture() -> (ServerConfig, Certificate) {
    let mut ca = CertificateParams::new(Vec::new()).unwrap();
    ca.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let ca = CertifiedIssuer::self_signed(ca, KeyPair::generate().unwrap()).unwrap();
    let leaf = KeyPair::generate().unwrap();
    let cert = CertificateParams::new(vec![HOST.to_owned()])
        .unwrap()
        .signed_by(&leaf, &ca)
        .unwrap();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(leaf.serialize_der()));
    let provider = rustls::crypto::CryptoProvider::get_default().unwrap();
    let config = ServerConfig::builder_with_provider(Arc::clone(provider))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert.der().clone()], key)
        .unwrap();
    (config, Certificate::from_der(ca.der()).unwrap())
}

fn accept(loopback: &TcpListener) -> io::Result<TcpStream> {
    let until = Instant::now() + TIMEOUT;
    loop {
        match loopback.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false)?;
                stream.set_read_timeout(Some(TIMEOUT))?;
                stream.set_write_timeout(Some(TIMEOUT))?;
                return Ok(stream);
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                if Instant::now() >= until {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "no loopback client",
                    ));
                }
                thread::sleep(Duration::from_millis(5));
            }
            Err(error) => return Err(error),
        }
    }
}

fn reply_to_get(tls: impl io::Read + Write) -> io::Result<()> {
    let mut tls = BufReader::new(tls);
    let mut line = String::new();
    tls.read_line(&mut line)?;
    assert_eq!(line, "GET /tls-smoke HTTP/1.1\r\n");
    loop {
        line.clear();
        if tls.read_line(&mut line)? == 0 {
            return Err(io::Error::from(io::ErrorKind::UnexpectedEof));
        }
        if line == "\r\n" {
            break;
        }
    }
    let mut tls = tls.into_inner();
    write!(
        tls,
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{BODY}",
        BODY.len()
    )?;
    tls.flush()
}

fn serve(listener: TcpListener, config: ServerConfig) -> io::Result<()> {
    let config = Arc::new(config);
    let mut stream = accept(&listener)?;
    let mut positive = ServerConnection::new(Arc::clone(&config)).unwrap();
    reply_to_get(Stream::new(&mut positive, &mut stream))?;
    positive.send_close_notify();
    positive.complete_io(&mut stream)?;
    drop(stream);

    // Untrusted CA and wrong host must fail during TLS, before any HTTP.
    for expected in [
        AlertDescription::UnknownCA,
        AlertDescription::BadCertificate,
    ] {
        let mut stream = accept(&listener)?;
        let mut negative = ServerConnection::new(Arc::clone(&config)).unwrap();
        let error = negative.complete_io(&mut stream).unwrap_err();
        assert_eq!(
            error
                .get_ref()
                .and_then(<dyn std::error::Error + Send + Sync>::downcast_ref::<rustls::Error>),
            Some(&rustls::Error::AlertReceived(expected)),
            "expected TLS alert {expected:?}: {error:?}"
        );
    }
    Ok(())
}

fn client(addr: SocketAddr, roots: Vec<Certificate>) -> Client {
    // Exactly the fixture trust roots; never consult or modify the OS trust store.
    Client::builder()
        .tls_certs_only(roots)
        .resolve(HOST, addr)
        .resolve(WRONG_HOST, addr)
        .https_only(true)
        .no_proxy()
        .redirect(Policy::none())
        .timeout(TIMEOUT)
        .build()
        .unwrap()
}

#[tokio::test(flavor = "current_thread")]
async fn negotiated_https_checks_ca_and_server_name() {
    tiktools_tls::ensure_default_crypto_provider();
    let (config, ca) = fixture();
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || serve(listener, config));
    let good = format!("https://{HOST}:{}/tls-smoke", addr.port());
    let wrong = format!("https://{WRONG_HOST}:{}/tls-smoke", addr.port());
    let trusted = client(addr, vec![ca]);
    let response = trusted.get(&good).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.text().await.unwrap(), BODY);

    let untrusted = client(addr, Vec::new())
        .get(&good)
        .send()
        .await
        .unwrap_err();
    assert!(
        untrusted.is_connect() && !untrusted.is_timeout(),
        "{untrusted:?}"
    );
    let bad_name = trusted.get(&wrong).send().await.unwrap_err();
    assert!(
        bad_name.is_connect() && !bad_name.is_timeout(),
        "{bad_name:?}"
    );
    server.join().unwrap().unwrap();
}
