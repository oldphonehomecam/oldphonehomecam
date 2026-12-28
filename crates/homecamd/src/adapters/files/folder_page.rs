//! A folder as a page.

use std::fmt::Write as _;
use std::path::Path;

use crate::models::escaping::esc;

pub(crate) fn size(n: u64) -> String {
    match n {
        n if n >= 1 << 30 => format!("{:.1} GB", n as f64 / f64::from(1u32 << 30)),
        n if n >= 1 << 20 => format!("{:.1} MB", n as f64 / f64::from(1u32 << 20)),
        n if n >= 1 << 10 => format!("{} KB", n >> 10),
        n => format!("{n} B"),
    }
}

/// A folder as a page: where it is on the home computer, the way up, then its folders and files.
pub(crate) fn listing(dir: &Path, parts: &[String], names: &[(String, String)]) -> std::io::Result<String> {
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
        let (href, n) = if *file {
            (name.clone(), size(*len))
        } else {
            (format!("{name}/"), String::new())
        };
        let _ = write!(
            h,
            "<tr><td><a href=\"{}\">{}</a></td><td class=n>{n}</td></tr>",
            esc(&href),
            esc(&label)
        );
    }
    h.push_str("</table></html>");
    Ok(h)
}
