//! Small helpers over the browser APIs.

use js_sys::{Promise, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

pub type Res<T> = Result<T, String>;

/// A readable message from a JS exception or value.
pub fn msg(e: JsValue) -> String {
    if let Some(e) = e.dyn_ref::<js_sys::Error>() {
        return String::from(e.message());
    }
    e.as_string().unwrap_or_else(|| format!("{e:?}"))
}

/// Await a promise (of any declared type) and cast its value.
pub async fn wait<T: JsCast>(p: impl JsCast) -> Res<T> {
    wait_any(p).await?.dyn_into::<T>().map_err(|v| format!("unexpected value {v:?}"))
}

pub async fn wait_any(p: impl JsCast) -> Res<JsValue> {
    JsFuture::from(p.unchecked_into::<Promise>()).await.map_err(msg)
}

pub fn window() -> web_sys::Window {
    web_sys::window().expect("a window")
}

pub async fn sleep(ms: i32) {
    let p = Promise::new(&mut |resolve, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
    });
    let _ = JsFuture::from(p).await;
}

/// UTC milliseconds now.
pub fn now_ms() -> i64 {
    js_sys::Date::now() as i64
}

/// Monotonic seconds (performance.now).
pub fn mono() -> f64 {
    window().performance().map(|p| p.now() / 1000.0).unwrap_or(0.0)
}

pub fn get(o: &JsValue, key: &str) -> JsValue {
    Reflect::get(o, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED)
}

pub fn set(o: &JsValue, key: &str, v: impl Into<JsValue>) {
    let _ = Reflect::set(o, &JsValue::from_str(key), &v.into());
}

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

/// The query parameter `name` of the page URL.
pub fn param(name: &str) -> Option<String> {
    let search = window().location().search().ok()?;
    web_sys::UrlSearchParams::new_with_str(&search).ok()?.get(name).filter(|v| !v.is_empty())
}

pub fn bytes(buf: &JsValue) -> Vec<u8> {
    js_sys::Uint8Array::new(buf).to_vec()
}

/// Call `f` every `ms` milliseconds until the returned guard is dropped.
pub struct Interval {
    id: i32,
    _f: Closure<dyn FnMut()>,
}

impl Interval {
    pub fn new(ms: i32, f: impl FnMut() + 'static) -> Interval {
        let f = Closure::<dyn FnMut()>::new(f);
        let id = window().set_interval_with_callback_and_timeout_and_arguments_0(f.as_ref().unchecked_ref(), ms).expect("setInterval");
        Interval { id, _f: f }
    }
}

impl Drop for Interval {
    fn drop(&mut self) {
        window().clear_interval_with_handle(self.id);
    }
}

/// `fetch` returning the body as text; errors on HTTP failures.
pub async fn fetch_text(url: &str, post_json: Option<&str>) -> Res<String> {
    let init = web_sys::RequestInit::new();
    if let Some(body) = post_json {
        init.set_method("POST");
        init.set_body(&JsValue::from_str(body));
        let h = web_sys::Headers::new().map_err(msg)?;
        h.set("content-type", "application/json").map_err(msg)?;
        init.set_headers(&h);
    }
    let r: web_sys::Response = wait(window().fetch_with_str_and_init(url, &init)).await?;
    let text = wait_any(r.text().map_err(msg)?).await?.as_string().unwrap_or_default();
    if !r.ok() {
        return Err(if text.is_empty() { format!("HTTP {}", r.status()) } else { text });
    }
    Ok(text)
}
