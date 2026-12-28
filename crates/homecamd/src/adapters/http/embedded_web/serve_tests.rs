//! Who gets which bytes.

use axum::body::to_bytes;
use axum::http::{header, HeaderMap, Method, StatusCode};

use crate::adapters::http::embedded_web::serve::serve;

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
    assert_eq!(
        r_spa.headers().get(header::CONTENT_TYPE).unwrap(),
        "text/html; charset=utf-8"
    );
    let html = to_bytes(r_spa.into_body(), 1 << 20).await.unwrap();
    assert!(
        String::from_utf8_lossy(&html).contains("<!doctype html>")
            || String::from_utf8_lossy(&html).contains("<!DOCTYPE html>")
    );
}
