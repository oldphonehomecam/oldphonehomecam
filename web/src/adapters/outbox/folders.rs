//! The folders of the Origin Private File System, and the room in it.

use crate::adapters::js::{failure, wait, wait_any};
use crate::adapters::page;
use crate::models::res::Res;
use js_sys::{AsyncIterator, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use web_sys::{FileSystemDirectoryHandle, FileSystemFileHandle, FileSystemGetDirectoryOptions};

pub(crate) async fn subdir(d: &FileSystemDirectoryHandle, name: &str) -> Res<FileSystemDirectoryHandle> {
    let o = FileSystemGetDirectoryOptions::new();
    o.set_create(true);
    wait(d.get_directory_handle_with_options(name, &o)).await
}

/// (name, handle) of every entry in a folder.
pub(crate) async fn entries(d: &FileSystemDirectoryHandle) -> Res<Vec<(String, JsValue)>> {
    let it: AsyncIterator = d.entries();
    let mut out = vec![];
    loop {
        let r = wait_any(it.next().map_err(failure)?).await?;
        if Reflect::get(&r, &"done".into()).map_or(true, |v| v.is_truthy()) {
            return Ok(out);
        }
        let pair: js_sys::Array = Reflect::get(&r, &"value".into()).map_err(failure)?.unchecked_into();
        out.push((pair.get(0).as_string().unwrap_or_default(), pair.get(1)));
    }
}

/// (bytes used, bytes granted) by the browser for this home; (0, MAX) if it won't say.
pub(crate) async fn storage_estimate() -> (u64, u64) {
    let Ok(promise) = page::window().navigator().storage().estimate() else {
        return (0, u64::MAX);
    };
    let Ok(e) = wait_any(promise).await else {
        return (0, u64::MAX);
    };
    let field = |k: &str| {
        Reflect::get(&e, &k.into())
            .ok()
            .and_then(|v| v.as_f64())
            .map(|v| v as u64)
    };
    (field("usage").unwrap_or(0), field("quota").unwrap_or(u64::MAX))
}

pub(crate) async fn file_size(h: &JsValue) -> u64 {
    let h: &FileSystemFileHandle = h.unchecked_ref();
    match wait::<web_sys::File>(h.get_file()).await {
        Ok(f) => f.size() as u64,
        Err(_) => 0,
    }
}
