//! What this browser keeps, and this device's id in it.

use crate::adapters::page::window;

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
