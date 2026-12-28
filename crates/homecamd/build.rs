use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-env-changed=HOMECAM_WEB_DIR");
    if env::var_os("CARGO_FEATURE_EMBED_WEB").is_none() {
        return;
    }
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let web_dir = env::var_os("HOMECAM_WEB_DIR").map_or_else(|| manifest.join("../../web/dist"), PathBuf::from);
    let web_dir = fs::canonicalize(&web_dir).unwrap_or_else(|e| {
        panic!(
            "embed-web: cannot find web dist dir {}: {e} (run web/build.sh first)",
            web_dir.display()
        )
    });

    // (url path, file relative to web_dir, content-type, brotli-compressed)
    let assets: &[(&str, &str, &str, bool)] = &[
        ("/index.html", "index.html.br", "text/html; charset=utf-8", true),
        ("/style.css", "style.css.br", "text/css; charset=utf-8", true),
        ("/app.js", "app.js.br", "application/javascript; charset=utf-8", true),
        ("/app_bg.wasm", "app_bg.wasm.br", "application/wasm", true),
        (
            "/manifest.webmanifest",
            "manifest.webmanifest.br",
            "application/manifest+json",
            true,
        ),
        ("/icons/icon.svg", "icons/icon.svg.br", "image/svg+xml", true),
        ("/icons/icon-180.png", "icons/icon-180.png", "image/png", false),
        ("/icons/icon-192.png", "icons/icon-192.png", "image/png", false),
        ("/icons/icon-512.png", "icons/icon-512.png", "image/png", false),
    ];

    let mut out = String::from("pub struct Asset { pub path: &'static str, pub mime: &'static str, pub br: bool, pub etag: &'static str, pub bytes: &'static [u8] }\n");
    out.push_str("pub const ASSETS: &[Asset] = &[\n");
    for &(url, rel, mime, br) in assets {
        let full = web_dir.join(rel);
        assert!(full.is_file(), "embed-web: missing asset {}", full.display());
        println!("cargo:rerun-if-changed={}", full.display());
        let data = fs::read(&full).expect("read web asset");
        let etag = fnv1a_hex(&data);
        let escaped = escape_path(&full);
        let _ = writeln!(out, "    Asset {{ path: {url:?}, mime: {mime:?}, br: {br}, etag: \"\\\"{etag}\\\"\", bytes: include_bytes!(\"{escaped}\") }},");
    }
    out.push_str("];\n");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    fs::write(out_dir.join("embedded_web.rs"), out).expect("write embedded_web.rs");
}

fn fnv1a_hex(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

fn escape_path(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"")
}
