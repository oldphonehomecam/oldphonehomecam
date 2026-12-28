//! Serves the web app's files that are inside this program.

use axum::body::Body;
use axum::http::{header, HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};

use crate::adapters::http::embedded_web::encoding::{accepts_br, decompress_br};
use crate::adapters::http::embedded_web::files::{Asset, ASSETS};

pub(crate) fn find(path: &str) -> &'static Asset {
    ASSETS.iter().find(|a| a.path == path).unwrap_or(&ASSETS[0])
}

/// Axum fallback handler for the embedded web app.
pub async fn serve(method: Method, uri: Uri, headers: HeaderMap) -> Response {
    if !matches!(method, Method::GET | Method::HEAD) {
        return StatusCode::METHOD_NOT_ALLOWED.into_response();
    }
    let path = uri.path();
    let asset = if path == "/" { &ASSETS[0] } else { find(path) };
    if headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|tag| tag == asset.etag)
    {
        return Response::builder()
            .status(StatusCode::NOT_MODIFIED)
            .header(header::ETAG, asset.etag)
            .header(header::CACHE_CONTROL, "no-cache")
            .body(Body::empty())
            .expect("304 response");
    }
    let head = method == Method::HEAD;
    if !asset.br {
        let mut r = Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, asset.mime)
            .header(header::ETAG, asset.etag)
            .header(header::CACHE_CONTROL, "no-cache");
        r = r.header(header::CONTENT_LENGTH, asset.bytes.len());
        return r
            .body(if head { Body::empty() } else { Body::from(asset.bytes) })
            .expect("asset response");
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
