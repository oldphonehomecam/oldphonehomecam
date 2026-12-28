//! A path under the home's folder of videos, and nothing outside it.

use std::path::{Path, PathBuf};

use crate::models::escaping::percent_decode;

/// The path's parts, `None` for anything that could step outside (`..`, hidden names).
pub(crate) fn parts(rel: &str) -> Option<Vec<String>> {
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

/// `base/parts`, if it exists and is still inside `base` once links are followed.
pub(crate) fn inside(base: &Path, parts: &[String]) -> Option<PathBuf> {
    let base = base.canonicalize().ok()?;
    let full = parts.iter().fold(base.clone(), |p, x| p.join(x)).canonicalize().ok()?;
    full.starts_with(&base).then_some(full)
}
