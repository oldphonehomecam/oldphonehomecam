//! The home's other computers, for when this page's one is off.

use crate::adapters::http;
use crate::adapters::page::window;
use crate::adapters::storage::{local_get, local_set};

/// On the home Wi-Fi: the pages of the home's other computers, for when this page's one is off.
pub(crate) const OTHERS: &str = "hc_computers";

/// Remember those a browser may go to from here (as secure as this page).
pub fn keep_others<'a>(urls: impl Iterator<Item = &'a String>) {
    let here = window().location();
    let (origin, scheme) = (here.origin().unwrap_or_default(), here.protocol().unwrap_or_default());
    let mut urls: Vec<&String> = urls
        .filter(|u| u.starts_with(&format!("{scheme}//")) && **u != origin)
        .collect();
    urls.dedup();
    local_set(OTHERS, &serde_json::to_string(&urls).unwrap_or_default());
}

pub fn others() -> Vec<String> {
    local_get(OTHERS)
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Ask this home computer about the others, for when it's off.
pub(crate) async fn learn_others() {
    let Ok(t) = http::fetch_text("/api/computers", None).await else {
        return;
    };
    let v: serde_json::Value = serde_json::from_str(&t).unwrap_or_default();
    let urls: Vec<String> = serde_json::from_value(v["urls"].clone()).unwrap_or_default();
    keep_others(urls.iter());
}
