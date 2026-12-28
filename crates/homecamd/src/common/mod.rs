//! Code more than one role uses: certificates and TLS, the owner's login, piece exchange,
//! live fan-out, the owner's voice messages, the disk floor, and what the home's programs leave each other in the store.

pub mod acme;
pub mod auth;
pub mod cli;
pub mod floor;
pub mod live;
pub mod marks;
pub mod rtsp;
pub mod sync;
pub mod voice;
#[cfg(feature = "embed-web")]
pub mod web_embed;

/// Another of the home's programs (`homecamd-<role>`), next to this one, if it's there.
pub fn program(role: &str) -> Option<std::path::PathBuf> {
    let p = std::env::current_exe().ok()?.with_file_name(format!("homecamd-{role}{}", std::env::consts::EXE_SUFFIX));
    p.exists().then_some(p)
}

/// Command to start a built-in role (`computer`, `camera`, `recaps`, `tray`, `service`): prefers a
/// dedicated `homecamd-<role>` binary next to this one, else falls back to the multi-call
/// `homecamd <role>` binary (so a single binary with zero symlinks works everywhere).
pub fn role_command(role: &'static str) -> Option<(std::path::PathBuf, Option<&'static str>)> {
    if let Some(p) = program(role) {
        return Some((p, None));
    }
    let me = std::env::current_exe().ok()?;
    let multi = me.with_file_name(format!("homecamd{}", std::env::consts::EXE_SUFFIX));
    if multi.exists() {
        return Some((multi, Some(role)));
    }
    None
}

/// Wall-clock time, seconds since 1970.
pub fn unix() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Wall-clock time, milliseconds since 1970 (UTC, as pieces and cameras store it).
pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// A home name's id: what its page names end under (`<id>.<zone>`; `cloud/dns.rs`, `home/names.rs`).
pub fn valid_name_id(id: &str) -> bool {
    (6..=32).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// The web app's files (`index.html` for any other path). Browsers ask again each time whether
/// they changed (a 304 when not): the files keep their names across updates, so without it a
/// browser runs the old app for a while after one.
pub fn web_app(dir: &std::path::Path) -> tower_http::set_header::SetResponseHeader<tower_http::services::ServeDir<tower_http::services::ServeFile>, axum::http::HeaderValue> {
    use tower::Layer;
    let files = tower_http::services::ServeDir::new(dir).precompressed_br().precompressed_gzip().fallback(tower_http::services::ServeFile::new(dir.join("index.html")));
    tower_http::set_header::SetResponseHeaderLayer::overriding(axum::http::header::CACHE_CONTROL, axum::http::HeaderValue::from_static("no-cache")).layer(files)
}
