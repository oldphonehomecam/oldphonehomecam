//! One question to a camera (SOAP over HTTP).

use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

use crate::adapters::onvif::login::Login;

pub(crate) const BIGGEST: u64 = 1 << 20;

/// Post a question; the answer, when it's XML of this kind (also a refusal).
pub(crate) async fn ask(host: &str, port: u16, path: &str, login: Option<&Login<'_>>, body: &str) -> Option<String> {
    let header = login.map_or_default(Login::header);
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><s:Envelope xmlns:s="http://www.w3.org/2003/05/soap-envelope">{header}<s:Body>{body}</s:Body></s:Envelope>"#
    );
    let post = format!("POST {path} HTTP/1.1\r\nHost: {host}:{port}\r\nContent-Type: application/soap+xml; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{xml}", xml.len());
    let mut s = timeout(Duration::from_secs(2), TcpStream::connect((host, port)))
        .await
        .ok()?
        .ok()?;
    let answer = timeout(Duration::from_secs(8), async {
        s.write_all(post.as_bytes()).await.ok()?;
        let mut all = vec![];
        // one that keeps the line open is done when its message is whole
        while all.len() < BIGGEST as usize && !complete(&all) {
            if s.read_buf(&mut all).await.ok()? == 0 {
                break;
            }
        }
        Some(all)
    })
    .await
    .ok()??;
    let answer = String::from_utf8_lossy(&answer).into_owned();
    if answer.split(' ').nth(1) == Some("401") {
        return Some("NotAuthorized".into());
    }
    let xml = answer.split_once("\r\n\r\n")?.1;
    xml.contains("Envelope").then(|| xml.to_string())
}

pub(crate) fn complete(answer: &[u8]) -> bool {
    let tail = &answer[answer.len().saturating_sub(64)..];
    String::from_utf8_lossy(tail)
        .trim_end()
        .trim_end_matches('0')
        .trim_end()
        .ends_with("Envelope>")
}

pub(crate) fn refused(xml: &str) -> bool {
    [
        "NotAuthorized",
        "Not Authorized",
        "FailedAuthentication",
        "not authorized",
    ]
    .iter()
    .any(|w| xml.contains(w))
}
