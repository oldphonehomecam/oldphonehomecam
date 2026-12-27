//! Precompressed web app embedded inside the `homecamd` binary (`embed-web` feature): ~950 KB
//! total (.br + PNG icons). Serves `.br` zero-copy to clients that accept Brotli (HTTPS /
//! localhost browsers) and inflates on the fly for plain-HTTP LAN clients without `br`.

use std::io::Read as _;

use axum::body::Body;
use axum::http::{header, HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};

include!(concat!(env!("OUT_DIR"), "/embedded_web.rs"));

fn find(path: &str) -> &'static Asset {
    ASSETS.iter().find(|a| a.path == path).unwrap_or(&ASSETS[0])
}

fn accepts_br(headers: &HeaderMap) -> bool {
    headers.get(header::ACCEPT_ENCODING).and_then(|v| v.to_str().ok()).is_some_and(|v| {
        v.split(',').any(|p| {
            let mut parts = p.split(';');
            let enc = parts.next().is_some_and(|e| e.trim().eq_ignore_ascii_case("br"));
            let zero = parts.any(|q| q.trim().strip_prefix("q=").or_else(|| q.trim().strip_prefix("Q=")).and_then(|n| n.trim().parse::<f32>().ok()).is_some_and(|n| n <= 0.0));
            enc && !zero
        })
    })
}

fn decompress_br(data: &[u8]) -> Result<Vec<u8>, std::io::Error> {
    let mut out = Vec::with_capacity(data.len().saturating_mul(3));
    brotli_decompressor::Decompressor::new(data, 4096).read_to_end(&mut out)?;
    Ok(out)
}

/// Axum fallback handler for the embedded web app.
pub async fn serve(method: Method, uri: Uri, headers: HeaderMap) -> Response {
    if !matches!(method, Method::GET | Method::HEAD) {
        return StatusCode::METHOD_NOT_ALLOWED.into_response();
    }
    let path = uri.path();
    let asset = if path == "/" { &ASSETS[0] } else { find(path) };
    if headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()).is_some_and(|tag| tag == asset.etag) {
        return Response::builder().status(StatusCode::NOT_MODIFIED).header(header::ETAG, asset.etag).header(header::CACHE_CONTROL, "no-cache").body(Body::empty()).expect("304 response");
    }
    let head = method == Method::HEAD;
    if !asset.br {
        let mut r = Response::builder().status(StatusCode::OK).header(header::CONTENT_TYPE, asset.mime).header(header::ETAG, asset.etag).header(header::CACHE_CONTROL, "no-cache");
        r = r.header(header::CONTENT_LENGTH, asset.bytes.len());
        return r.body(if head { Body::empty() } else { Body::from(asset.bytes) }).expect("asset response");
    }
    if accepts_br(&headers) {
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, asset.mime)
            .header(header::CONTENT_ENCODING, "br")
            .header(header::VARY, "Accept-Encoding")
            .header(header::ETAG, asset.etag)
            .header(header::CACHE_CONTROL, "no-cache")
            .header(header::CONTENT_LENGTH, asset.bytes.len())
            .body(if head { Body::empty() } else { Body::from(asset.bytes) })
            .expect("br response");
    }
    match decompress_br(asset.bytes) {
        Ok(raw) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, asset.mime)
            .header(header::VARY, "Accept-Encoding")
            .header(header::ETAG, asset.etag)
            .header(header::CACHE_CONTROL, "no-cache")
            .header(header::CONTENT_LENGTH, raw.len())
            .body(if head { Body::empty() } else { Body::from(raw) })
            .expect("raw response"),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;

    #[tokio::test]
    async fn serves_br_inflates_for_http_and_returns_304() {
        // HTTPS browser with br
        let mut h = HeaderMap::new();
        h.insert(header::ACCEPT_ENCODING, "gzip, deflate, br".parse().unwrap());
        let r = serve(Method::GET, "/app_bg.wasm".parse().unwrap(), h).await;
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(r.headers().get(header::CONTENT_ENCODING).unwrap(), "br");
        let etag = r.headers().get(header::ETAG).unwrap().clone();

        // Conditional reload -> 304
        let mut h304 = HeaderMap::new();
        h304.insert(header::IF_NONE_MATCH, etag);
        let r304 = serve(Method::GET, "/app_bg.wasm".parse().unwrap(), h304).await;
        assert_eq!(r304.status(), StatusCode::NOT_MODIFIED);

        // br;q=0 must NOT receive br
        let mut hq0 = HeaderMap::new();
        hq0.insert(header::ACCEPT_ENCODING, "br;q=0, gzip".parse().unwrap());
        let rq0 = serve(Method::GET, "/app_bg.wasm".parse().unwrap(), hq0).await;
        assert_eq!(rq0.status(), StatusCode::OK);
        assert!(rq0.headers().get(header::CONTENT_ENCODING).is_none());

        // Plain HTTP LAN client without br -> decompressed WASM magic
        let r_raw = serve(Method::GET, "/app_bg.wasm".parse().unwrap(), HeaderMap::new()).await;
        assert_eq!(r_raw.status(), StatusCode::OK);
        assert!(r_raw.headers().get(header::CONTENT_ENCODING).is_none());
        let body = to_bytes(r_raw.into_body(), 16 << 20).await.unwrap();
        assert_eq!(&body[..4], b"\0asm");

        // SPA fallback -> index.html
        let r_spa = serve(Method::GET, "/watch/kitchen".parse().unwrap(), HeaderMap::new()).await;
        assert_eq!(r_spa.status(), StatusCode::OK);
        assert_eq!(r_spa.headers().get(header::CONTENT_TYPE).unwrap(), "text/html; charset=utf-8");
        let html = to_bytes(r_spa.into_body(), 1 << 20).await.unwrap();
        assert!(String::from_utf8_lossy(&html).contains("<!doctype html>") || String::from_utf8_lossy(&html).contains("<!DOCTYPE html>"));
    }
}
