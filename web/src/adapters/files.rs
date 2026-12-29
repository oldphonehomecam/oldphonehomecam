//! Files for the person, saved: the browser's download, or the Android app's own.

use crate::adapters::js::{call, get};
use crate::adapters::page::window;
use wasm_bindgen::prelude::*;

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
