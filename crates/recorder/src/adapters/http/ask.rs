//! Asks a home computer something over HTTP.

use std::io::{ErrorKind, Read, Write};

use crate::adapters::socket::stream::connect;
use crate::models::endpoint::endpoint;

/// Ask a home computer (`what`: the method and path), and its JSON answer.
pub(crate) fn ask(computer: &str, what: &str, body: &str) -> Result<serde_json::Value, String> {
    let e = endpoint(computer)?;
    let mut s = connect(&e, None)?;
    let (hp, len) = (&e.hp, body.len());
    write!(s, "{what} HTTP/1.1\r\nHost: {hp}\r\nContent-Type: application/json\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n{body}").map_err(|e| e.to_string())?;
    let mut resp = vec![];
    // a TLS server may close without close_notify; what was read is the answer
    if let Err(err) = s.read_to_end(&mut resp) {
        if resp.is_empty() || err.kind() != ErrorKind::UnexpectedEof {
            return Err(err.to_string());
        }
    }
    let resp = String::from_utf8_lossy(&resp);
    let (head, body) = resp.split_once("\r\n\r\n").ok_or("no answer from the home computer")?;
    if !head.starts_with("HTTP/1.1 200") {
        return Err(format!(
            "the home computer answered {}",
            head.lines().next().unwrap_or("")
        ));
    }
    serde_json::from_str(body.trim()).map_err(|_| "this address isn't a home computer's".to_string())
}
