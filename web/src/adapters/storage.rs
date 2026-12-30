//! What this browser keeps, and this device's id in it.

use crate::adapters::js::{failure, wait_any};
use crate::adapters::page::window;
use crate::models::res::Res;

pub fn local_get(key: &str) -> Option<String> {
    window().local_storage().ok().flatten()?.get_item(key).ok().flatten()
}

pub fn local_set(key: &str, value: &str) {
    if let Some(s) = window().local_storage().ok().flatten() {
        let _ = s.set_item(key, value);
    }
}

/// A random id of `n` lowercase letters and digits.
pub fn random_id(n: usize) -> String {
    const A: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut b = vec![0u8; n];
    if let Ok(c) = window().crypto() {
        let _ = c.get_random_values_with_u8_array(&mut b);
    }
    b.iter().map(|x| A[*x as usize % A.len()] as char).collect()
}

/// This device's id: random, kept in local storage.
pub fn device_id() -> String {
    local_get("hc_device").unwrap_or_else(|| {
        let id = format!("d-{}", random_id(12));
        local_set("hc_device", &id);
        id
    })
}

/// Keep this value under `key` (none: forget it); whether it could.
pub fn local_keep(key: &str, value: Option<&str>) -> bool {
    window().local_storage().ok().flatten().is_some_and(|storage| {
        match value {
            Some(v) => storage.set_item(key, v),
            None => storage.remove_item(key),
        }
        .is_ok()
    })
}

/// Keep this for this tab only (`sessionStorage`).
pub(crate) fn tab_set(key: &str, value: &str) {
    if let Some(s) = tab_storage() {
        let _ = s.set_item(key, value);
    }
}

/// Read what this tab keeps under `key`, without removing it.
pub(crate) fn tab_get(key: &str) -> Option<String> {
    tab_storage()?.get_item(key).ok().flatten()
}

pub(crate) fn tab_remove(key: &str) {
    if let Some(s) = tab_storage() {
        let _ = s.remove_item(key);
    }
}

/// What this tab keeps under `key`, once: it is forgotten.
pub(crate) fn tab_take(key: &str) -> Option<String> {
    let s = tab_storage()?;
    let value = s.get_item(key).ok().flatten()?;
    let _ = s.remove_item(key);
    Some(value)
}

fn tab_storage() -> Option<web_sys::Storage> {
    window().session_storage().ok().flatten()
}

/// Ask the browser not to take this page's storage when it runs low on space.
pub(crate) async fn ask_to_last() -> Res<()> {
    let _ = wait_any(window().navigator().storage().persist().map_err(failure)?).await;
    Ok(())
}
