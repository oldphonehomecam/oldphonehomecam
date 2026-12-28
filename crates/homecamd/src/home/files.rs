//! The home's video files as they are on disk (`/files/`): a read-only listing of the home's
//! folder (`<store>/<home_id>/`: cameras, then days, then pieces), each file opened or downloaded
//! as it is. For anyone on the home network, as watching is. Never the store's root: it holds
//! the home computer's keys and the home name's secret.

use std::fmt::Write as _;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use tower::ServiceExt;

use super::connection;
use super::this_computer::ThisComputer;

/// `/files` and `/files/<path>`.
pub(super) async fn files(State(computer): State<Arc<ThisComputer>>, ConnectInfo(caller): ConnectInfo<SocketAddr>, req: Request) -> Response {
    if !(caller.ip().is_loopback() || connection::same_network(computer.lan_ip(), caller.ip())) {
        return (StatusCode::FORBIDDEN, "The video files open only on the home network.").into_response();
    }
    let path = req.uri().path().to_string();
    let Some(rel) = path.strip_prefix("/files") else { return StatusCode::NOT_FOUND.into_response() };
    if rel.is_empty() {
        return Redirect::permanent("/files/").into_response();
    }
    let Some(parts) = parts(rel) else { return StatusCode::NOT_FOUND.into_response() };
    let base = computer.store.lock().expect("store lock").root().join(&computer.home_id);
    let Some(full) = inside(&base, &parts) else { return StatusCode::NOT_FOUND.into_response() };
    if full.is_dir() {
        if !rel.ends_with('/') {
            return Redirect::permanent(&format!("{path}/")).into_response();
        }
        let names = camera_names(&computer);
        return match listing(&full, &parts, &names) {
            Ok(html) => ([(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-cache")], html).into_response(),
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
        };
    }
    // its error type is Infallible
    let Ok(r) = tower_http::services::ServeFile::new(&full).oneshot(req).await;
    r.into_response()
}

/// The path's parts, `None` for anything that could step outside (`..`, hidden names).
fn parts(rel: &str) -> Option<Vec<String>> {
    let mut v = vec![];
    for p in rel.split('/').filter(|p| !p.is_empty()) {
        let p = percent_decode(p)?;
        if p.starts_with('.') || p.contains(['/', '\\', '\0']) {
            return None;
        }
        v.push(p);
    }
    Some(v)
}

pub(super) fn percent_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            out.push(u8::from_str_radix(s.get(i + 1..i + 3)?, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// `base/parts`, if it exists and is still inside `base` once links are followed.
fn inside(base: &Path, parts: &[String]) -> Option<PathBuf> {
    let base = base.canonicalize().ok()?;
    let full = parts.iter().fold(base.clone(), |p, x| p.join(x)).canonicalize().ok()?;
    full.starts_with(&base).then_some(full)
}

fn camera_names(computer: &ThisComputer) -> Vec<(String, String)> {
    computer.home_info().cameras.into_iter().map(|c| (c.id, c.name)).collect()
}

pub(super) fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn size(n: u64) -> String {
    match n {
        n if n >= 1 << 30 => format!("{:.1} GB", n as f64 / f64::from(1u32 << 30)),
        n if n >= 1 << 20 => format!("{:.1} MB", n as f64 / f64::from(1u32 << 20)),
        n if n >= 1 << 10 => format!("{} KB", n >> 10),
        n => format!("{n} B"),
    }
}

/// A folder as a page: where it is on the home computer, the way up, then its folders and files.
fn listing(dir: &Path, parts: &[String], names: &[(String, String)]) -> std::io::Result<String> {
    let mut entries: Vec<(bool, String, u64)> = std::fs::read_dir(dir)?
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let m = e.metadata().ok()?;
            (!name.starts_with('.')).then(|| (!m.is_dir(), name, m.len()))
        })
        .collect();
    entries.sort();
    let named = |id: &str| names.iter().find(|(i, _)| i == id).map(|(_, n)| n.clone());
    let title = match parts.first() {
        None => "The home's video files".to_string(),
        Some(camera) => {
            let camera = named(camera).unwrap_or_else(|| camera.clone());
            if parts.len() == 1 {
                camera
            } else {
                format!("{camera} · {}", parts[1..].join("-"))
            }
        }
    };
    let mut h = String::new();
    let _ = write!(
        h,
        "<!doctype html><html lang=en><meta charset=utf-8><meta name=viewport content=\"width=device-width,initial-scale=1\"><title>{t} · homecam</title>\
         <style>body{{font:15px/1.5 system-ui,sans-serif;background:#14151a;color:#e6e6e6;max-width:900px;margin:0 auto;padding:16px}}a{{color:#7fb0ff}}\
         .where{{color:#9aa0a6;font-size:13px;word-break:break-all}}table{{border-collapse:collapse;width:100%}}td{{padding:3px 8px;border-bottom:1px solid #2a2c33}}\
         td.n{{text-align:right;color:#9aa0a6;white-space:nowrap}}</style>\
         <p><a href=\"/watch\">homecam</a></p><h1>{t}</h1><p class=where>On the home computer: {w}</p><table>",
        t = esc(&title),
        w = esc(&dir.display().to_string())
    );
    if !parts.is_empty() {
        h.push_str("<tr><td><a href=\"../\">↑ Up</a></td><td></td></tr>");
    }
    if entries.is_empty() {
        h.push_str("<tr><td>Nothing here yet.</td><td></td></tr>");
    }
    for (file, name, len) in &entries {
        let label = match (parts.is_empty(), file) {
            (true, false) => named(name).map_or_else(|| name.clone(), |n| format!("{n} ({name})")),
            _ => name.clone(),
        };
        let (href, n) = if *file { (name.clone(), size(*len)) } else { (format!("{name}/"), String::new()) };
        let _ = write!(h, "<tr><td><a href=\"{}\">{}</a></td><td class=n>{n}</td></tr>", esc(&href), esc(&label));
    }
    h.push_str("</table></html>");
    Ok(h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_steps_outside_the_home_folder() {
        assert_eq!(parts("/k-1/2026/12/15/").unwrap(), ["k-1", "2026", "12", "15"]);
        assert!(parts("/../index.sqlite").is_none());
        assert!(parts("/%2e%2e/name.json").is_none());
        assert!(parts("/k-1/%2F..").is_none());
        assert!(parts("/.hidden").is_none());
        let dir = std::env::temp_dir().join(format!("homecam-files-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("home/k-1")).unwrap();
        std::fs::write(dir.join("name.json"), "secret").unwrap();
        std::os::unix::fs::symlink(dir.join("name.json"), dir.join("home/k-1/link")).unwrap();
        let base = dir.join("home");
        assert!(inside(&base, &["k-1".into()]).is_some());
        assert!(inside(&base, &["k-1".into(), "link".into()]).is_none(), "a link out of the folder");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_folder_lists_folders_first_with_camera_names() {
        let dir = std::env::temp_dir().join(format!("homecam-list-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("k-1")).unwrap();
        std::fs::write(dir.join("a.txt"), "x").unwrap();
        let html = listing(&dir, &[], &[("k-1".into(), "Front <door>".into())]).unwrap();
        assert!(html.contains("Front &lt;door&gt; (k-1)"));
        assert!(html.find("k-1/").unwrap() < html.find("a.txt").unwrap());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
