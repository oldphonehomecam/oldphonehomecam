//! The web app's files are kept as Brotli: who takes it, and undoing it for who doesn't.

use std::io::Read as _;

use axum::http::{header, HeaderMap};

pub(crate) fn accepts_br(headers: &HeaderMap) -> bool {
    headers
        .get(header::ACCEPT_ENCODING)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| {
            v.split(',').any(|p| {
                let mut parts = p.split(';');
                let enc = parts.next().is_some_and(|e| e.trim().eq_ignore_ascii_case("br"));
                let zero = parts.any(|q| {
                    q.trim()
                        .strip_prefix("q=")
                        .or_else(|| q.trim().strip_prefix("Q="))
                        .and_then(|n| n.trim().parse::<f32>().ok())
                        .is_some_and(|n| n <= 0.0)
                });
                enc && !zero
            })
        })
}

pub(crate) fn decompress_br(data: &[u8]) -> Result<Vec<u8>, std::io::Error> {
    let mut out = Vec::with_capacity(data.len().saturating_mul(3));
    brotli_decompressor::Decompressor::new(data, 4096).read_to_end(&mut out)?;
    Ok(out)
}
