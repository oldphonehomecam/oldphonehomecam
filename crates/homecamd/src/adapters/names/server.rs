//! The names server: questions as JSON.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use shared::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// POST JSON to the names server (`https://host[:port]`, or `http://` for tests); the body of a
/// 200 answer.
pub(crate) async fn post(server: &str, path: &str, body: &str, ca: Option<&Path>) -> Result<String, Error> {
    let (tls, rest) = match server.trim_end_matches('/').split_once("://") {
        Some(("https", r)) => (true, r.to_string()),
        Some(("http", r)) => (false, r.to_string()),
        _ => return Err(format!("names server {server:?}: use https://host").into()),
    };
    let host = rest.rsplit_once(':').map_or(rest.as_str(), |(h, _)| h).to_string();
    let addr = if rest.contains(':') {
        rest.clone()
    } else {
        format!("{rest}:{}", if tls { 443 } else { 80 })
    };
    let req = format!("POST {path} HTTP/1.1\r\nHost: {rest}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    let tcp = tokio::time::timeout(Duration::from_secs(10), tokio::net::TcpStream::connect(&addr)).await??;
    let mut raw = vec![];
    let io = async {
        if tls {
            let cfg = Arc::new(crate::adapters::cloud::connect::client_tls(ca)?);
            let mut s = tokio_rustls::TlsConnector::from(cfg)
                .connect(rustls::pki_types::ServerName::try_from(host.clone())?, tcp)
                .await?;
            s.write_all(req.as_bytes()).await?;
            s.read_to_end(&mut raw).await?;
        } else {
            let mut s = tcp;
            s.write_all(req.as_bytes()).await?;
            s.read_to_end(&mut raw).await?;
        }
        Ok::<_, Error>(())
    };
    tokio::time::timeout(Duration::from_secs(30), io).await??;
    let text = String::from_utf8_lossy(&raw);
    let (head, body) = text
        .split_once("\r\n\r\n")
        .ok_or("the names server's answer has no body")?;
    let status = head.split_whitespace().nth(1).unwrap_or("");
    let body = if head.to_ascii_lowercase().contains("transfer-encoding: chunked") {
        unchunk(body)
    } else {
        body.to_string()
    };
    if status != "200" {
        return Err(format!("the names server said {status}: {}", body.trim()).into());
    }
    Ok(body)
}

/// A chunked body as one.
pub(crate) fn unchunk(mut b: &str) -> String {
    let mut out = String::new();
    while let Some((size, rest)) = b.split_once("\r\n") {
        let n = usize::from_str_radix(size.trim(), 16).unwrap_or(0);
        if n == 0 || rest.len() < n {
            break;
        }
        out.push_str(&rest[..n]);
        b = rest[n..].trim_start_matches("\r\n");
    }
    out
}
