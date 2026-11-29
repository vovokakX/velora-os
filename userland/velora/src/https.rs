//! HTTPS GET with rustls (pure-Rust RustCrypto provider, D64) over a
//! vlibc TCP socket. Certificates are checked against the Mozilla roots of
//! `webpki-roots` and the clock of the system.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use rustls::client::UnbufferedClientConnection;
use rustls::pki_types::{ServerName, UnixTime};
use rustls::unbuffered::{
    ConnectionState, EncodeError, EncryptError, InsufficientSizeError, UnbufferedStatus,
};
use rustls::{ClientConfig, RootCertStore};
use velora_http::{Response, Url};
use vlibc::net::{self, TcpStream};

const AGENT: &str = "Velora-update/1";

#[derive(Debug)]
struct Clock;

impl rustls::time_provider::TimeProvider for Clock {
    fn current_time(&self) -> Option<UnixTime> {
        let t = vlibc::time::realtime().ok()?;
        Some(UnixTime::since_unix_epoch(t))
    }
}

fn fill(buf: &mut [u8]) -> Result<(), getrandom::Error> {
    vlibc::process::random(buf);
    Ok(())
}
getrandom::register_custom_getrandom!(fill);

fn config() -> Result<Arc<ClientConfig>, String> {
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let c = ClientConfig::builder_with_details(
        Arc::new(rustls_rustcrypto::provider()),
        Arc::new(Clock),
    )
    .with_safe_default_protocol_versions()
    .map_err(|e| format!("TLS: {}", e))?
    .with_root_certificates(roots)
    .with_no_client_auth();
    Ok(Arc::new(c))
}

fn net_err(what: &str, e: vlibc::Errno) -> String {
    format!("{}: error {}", what, e.0)
}

/// Reads more bytes from the socket into `buf[*used..]`. False at the end
/// of the stream.
fn recv(sock: &mut TcpStream, buf: &mut Vec<u8>, used: &mut usize) -> Result<bool, String> {
    if *used == buf.len() {
        buf.resize(buf.len() * 2, 0);
    }
    let n = sock
        .read(&mut buf[*used..])
        .map_err(|e| net_err("receive", e))?;
    *used += n;
    Ok(n > 0)
}

/// Sends `request` over TLS and returns everything the server sends back.
fn exchange(url: &Url, request: &[u8], progress: &mut dyn FnMut(usize)) -> Result<Vec<u8>, String> {
    let ip = net::resolve(&url.host).map_err(|e| format!("{}: {}", url.host, e.describe()))?;
    let mut sock = TcpStream::connect(ip, url.port).map_err(|e| net_err(&url.host, e))?;
    let name = ServerName::try_from(url.host.clone())
        .map_err(|_| format!("{}: not a host name", url.host))?;
    let mut conn =
        UnbufferedClientConnection::new(config()?, name).map_err(|e| format!("TLS: {}", e))?;
    let mut incoming = vec![0u8; 32 * 1024];
    let mut in_used = 0;
    let mut outgoing = vec![0u8; 32 * 1024];
    let mut out_used = 0;
    let mut sent = false;
    let mut data = Vec::new();
    loop {
        let UnbufferedStatus { mut discard, state } =
            conn.process_tls_records(&mut incoming[..in_used]);
        match state.map_err(|e| format!("TLS: {}", e))? {
            ConnectionState::ReadTraffic(mut st) => {
                while let Some(r) = st.next_record() {
                    let r = r.map_err(|e| format!("TLS: {}", e))?;
                    discard += r.discard;
                    data.extend_from_slice(r.payload);
                    progress(data.len());
                }
            }
            ConnectionState::EncodeTlsData(mut st) => loop {
                match st.encode(&mut outgoing[out_used..]) {
                    Ok(n) => {
                        out_used += n;
                        break;
                    }
                    Err(EncodeError::InsufficientSize(InsufficientSizeError { required_size })) => {
                        outgoing.resize(out_used + required_size, 0);
                    }
                    Err(e) => return Err(format!("TLS: {}", e)),
                }
            },
            ConnectionState::TransmitTlsData(st) => {
                sock.write_all(&outgoing[..out_used])
                    .map_err(|e| net_err("send", e))?;
                out_used = 0;
                st.done();
            }
            ConnectionState::BlockedHandshake => {
                if !recv(&mut sock, &mut incoming, &mut in_used)? {
                    return Err(format!(
                        "{}: the connection closed during the TLS handshake",
                        url.host
                    ));
                }
            }
            ConnectionState::WriteTraffic(mut st) => {
                if !sent {
                    loop {
                        match st.encrypt(request, &mut outgoing[out_used..]) {
                            Ok(n) => {
                                out_used += n;
                                break;
                            }
                            Err(EncryptError::InsufficientSize(InsufficientSizeError {
                                required_size,
                            })) => {
                                outgoing.resize(out_used + required_size, 0);
                            }
                            Err(e) => return Err(format!("TLS: {}", e)),
                        }
                    }
                    sock.write_all(&outgoing[..out_used])
                        .map_err(|e| net_err("send", e))?;
                    out_used = 0;
                    sent = true;
                } else if !recv(&mut sock, &mut incoming, &mut in_used)? {
                    // Closed without close_notify: the body's length is
                    // checked by HTTP and the files by their SHA-256.
                    break;
                }
            }
            ConnectionState::PeerClosed | ConnectionState::Closed => break,
            _ => return Err("TLS: unexpected state".to_string()),
        }
        if discard != 0 {
            incoming.copy_within(discard..in_used, 0);
            in_used -= discard;
        }
    }
    Ok(data)
}

/// GET over HTTPS, following up to 5 redirects (release files are served
/// from another host). Returns the final response and its body.
pub fn get(url: &str, accept: &str, progress: &mut dyn FnMut(usize)) -> Result<Vec<u8>, String> {
    let mut url = Url::parse(url).map_err(|_| format!("{}: not a valid URL", url))?;
    for _ in 0..6 {
        if !url.https {
            return Err(format!("{}: not https", url.host));
        }
        let req = format!(
            "GET {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: {}\r\nAccept: {}\r\nConnection: close\r\n\r\n",
            url.path,
            url.host_header(),
            AGENT,
            accept
        );
        let raw = exchange(&url, req.as_bytes(), progress)?;
        let (resp, at): (Response, usize) =
            velora_http::parse_head(&raw).map_err(|_| "not an HTTP response".to_string())?;
        if resp.is_redirect() {
            let loc = resp
                .header("location")
                .ok_or("a redirect without Location")?;
            url = url
                .join(loc)
                .map_err(|_| format!("bad redirect: {}", loc))?;
            continue;
        }
        if !(200..300).contains(&resp.status) {
            return Err(format!("HTTP {} {}", resp.status, resp.reason));
        }
        return velora_http::body(&resp, &raw[at..])
            .map_err(|_| "the response is cut short".to_string());
    }
    Err("too many redirects".to_string())
}
