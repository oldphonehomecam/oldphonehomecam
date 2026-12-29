//! Files for the person: saved, or handed to the share sheet.

use crate::adapters::android::app_share;
use crate::adapters::js::{call, failure, get, set, wait_any};
use crate::adapters::page::window;
use crate::models::failure::Failure;
use crate::models::res::Res;
use js_sys::Reflect;
use wasm_bindgen::prelude::*;

/// A file to hand to the share sheet.
pub type File = JsValue;

/// Download a UTF-8 JSON string as a file.
pub fn download_json(filename: &str, content: &str) {
    let bridge = get(&window().into(), "AndroidHomecam");
    if !bridge.is_undefined()
        && !bridge.is_null()
        && let Ok(f) = get(&bridge, "saveText").dyn_into::<js_sys::Function>()
    {
        let _ = f.call3(
            &bridge,
            &JsValue::from_str(filename),
            &JsValue::from_str("application/json"),
            &JsValue::from_str(content),
        );
        return;
    }
    let parts = js_sys::Array::of1(&JsValue::from_str(content));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type("application/json");
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    save(&url, filename);
    let _ = web_sys::Url::revoke_object_url(&url);
}

/// Save a blob (object URL) as a file: the browser's download (or the Android app's native
/// `MediaStore.Downloads` bridge when running inside the app's `WebView`).
pub fn save(url: &str, name: &str) {
    let bridge = get(&window().into(), "AndroidHomecam");
    if !bridge.is_undefined() && !bridge.is_null() && url.starts_with("blob:") {
        let f = js_sys::Function::new_with_args(
            "url,name",
            "fetch(url).then(function(r){return r.blob();}).then(function(b){var fr=new FileReader();fr.onloadend=function(){var s=String(fr.result||'');var i=s.indexOf(',');if(i>0){window.AndroidHomecam.saveBase64(name,b.type||'application/octet-stream',s.slice(i+1));}};fr.readAsDataURL(b);});",
        );
        let _ = f.call2(&JsValue::NULL, &JsValue::from_str(url), &JsValue::from_str(name));
        return;
    }
    let Some(a) = window().document().and_then(|d| d.create_element("a").ok()) else {
        return;
    };
    let _ = a.set_attribute("href", url);
    let _ = a.set_attribute("download", name);
    call(&a, "click", &JsValue::UNDEFINED);
}

/// A `File` of these bytes, to hand to the share sheet.
pub fn file(bytes: &[u8], name: &str, mime: &str) -> Option<File> {
    let ctor = get(&js_sys::global(), "File").dyn_into::<js_sys::Function>().ok()?;
    let opts = js_sys::Object::new();
    set(&opts, "type", mime);
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    Reflect::construct(&ctor, &js_sys::Array::of3(&parts, &name.into(), &opts)).ok()
}

pub(crate) fn share_data(files: &[JsValue], title: &str) -> JsValue {
    let d = js_sys::Object::new();
    set(&d, "files", files.iter().collect::<js_sys::Array>());
    if !title.is_empty() {
        set(&d, "title", title);
    }
    d.into()
}

/// A file's bytes as base64, and its name and type.
pub(crate) async fn base64(file: &JsValue) -> Res<[JsValue; 3]> {
    let read = js_sys::Function::new_with_args(
        "f",
        "return new Promise(function(ok,no){var r=new FileReader();r.onload=function(){var s=String(r.result);ok(s.slice(s.indexOf(',')+1));};r.onerror=function(){no(r.error);};r.readAsDataURL(f);});",
    );
    let bytes = wait_any(read.call1(&JsValue::NULL, file).map_err(failure)?).await?;
    Ok([get(file, "name"), get(file, "type"), bytes])
}

/// This browser can hand these files to the system's share sheet (phones, mostly).
pub fn can_share(files: &[JsValue]) -> bool {
    if files.len() == 1 && app_share().is_some() {
        return true;
    }
    let nav = window().navigator();
    let Ok(f) = get(&nav, "canShare").dyn_into::<js_sys::Function>() else {
        return false;
    };
    !files.is_empty()
        && f.call1(&nav, &share_data(files, ""))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
}

/// Open the share sheet with these files (call it from a click: browsers require one).
pub async fn share(files: &[File], title: &str) -> Res<()> {
    if let ([file], Some((bridge, f))) = (files, app_share()) {
        let [name, mime, bytes] = base64(file).await?;
        return f
            .apply(&bridge, &js_sys::Array::of4(&name, &mime, &bytes, &title.into()))
            .map(|_| ())
            .map_err(failure);
    }
    let nav = window().navigator();
    let f = get(&nav, "share")
        .dyn_into::<js_sys::Function>()
        .map_err(|_| Failure::CannotShare)?;
    let p = f.call1(&nav, &share_data(files, title)).map_err(failure)?;
    wait_any(p).await.map(|_| ())
}
