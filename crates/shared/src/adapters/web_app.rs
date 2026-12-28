//! The web app's files, from a folder.

/// The web app's files (`index.html` for any other path). Browsers ask again each time whether
/// they changed (a 304 when not): the files keep their names across updates, so without it a
/// browser runs the old app for a while after one.
pub fn web_app(
    dir: &std::path::Path,
) -> tower_http::set_header::SetResponseHeader<
    tower_http::services::ServeDir<tower_http::services::ServeFile>,
    axum::http::HeaderValue,
> {
    use tower::Layer;
    let files = tower_http::services::ServeDir::new(dir)
        .precompressed_br()
        .precompressed_gzip()
        .fallback(tower_http::services::ServeFile::new(dir.join("index.html")));
    tower_http::set_header::SetResponseHeaderLayer::overriding(
        axum::http::header::CACHE_CONTROL,
        axum::http::HeaderValue::from_static("no-cache"),
    )
    .layer(files)
}
