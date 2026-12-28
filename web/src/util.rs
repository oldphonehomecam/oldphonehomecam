//! Small helpers over the browser APIs.

use crate::locales::{fill, w};

use js_sys::{Promise, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

pub type Res<T> = Result<T, String>;

/// Starts a video. When a newer request pauses or replaces it first, the browser rejects `play()`
/// with "AbortError": expected (the newest request wins), so it is dropped; any other failure
/// still reaches the console.
pub fn play(video: &web_sys::HtmlVideoElement) {
    thread_local! {
        static QUIET: Closure<dyn FnMut(JsValue)> = Closure::new(|e: JsValue| {
            if e.dyn_ref::<web_sys::DomException>().is_none_or(|e| e.name() != "AbortError") {
                web_sys::console::error_1(&e);
            }
        });
    }
    if let Ok(p) = video.play() {
        QUIET.with(|q| {
            let _ = p.catch(q);
        });
    }
}

/// A readable message from a JS exception or value.
/// A JS event callback kept alive by its owner.
pub type Handler = Closure<dyn FnMut(JsValue)>;

#[allow(clippy::needless_pass_by_value, reason = "used as map_err(msg), which passes the error by value")]
pub fn msg(e: JsValue) -> String {
    if let Some(e) = e.dyn_ref::<js_sys::Error>() {
        return String::from(e.message());
    }
    e.as_string().unwrap_or_else(|| format!("{e:?}"))
}

/// Await a promise (of any declared type) and cast its value.
pub async fn wait<T: JsCast>(p: impl JsCast) -> Res<T> {
    wait_any(p).await?.dyn_into::<T>().map_err(|v| fill(w().errors.util_unexpected_value, &[("v", &format!("{v:?}"))]))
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
    window().performance().map_or(0.0, |p| p.now() / 1000.0)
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

/// True when running inside the Android app's embedded `WebPanel`.
pub fn is_android_embedded() -> bool {
    let bridge = get(&window().into(), "AndroidHomecam");
    let has_bridge = !bridge.is_undefined() && !bridge.is_null();
    let has_param = param("embedded").as_deref() == Some("android");
    if has_bridge || has_param {
        if let Ok(Some(ss)) = window().session_storage() {
            let _ = ss.set_item("hc_embedded", "android");
        }
        return true;
    }
    window().session_storage().ok().flatten().and_then(|ss| ss.get_item("hc_embedded").ok().flatten()).as_deref() == Some("android")
}

/// Notify the Android app shell that the SPA navigated to `path` so the native bottom bar stays synced.
pub fn android_route_changed(path: &str) {
    let bridge = get(&window().into(), "AndroidHomecam");
    if !bridge.is_undefined() && !bridge.is_null() {
        let _ = call(&bridge, "onRouteChanged", &JsValue::from_str(path));
    }
}

/// The Android app's chosen per-app language tags (empty when following the phone), or `None` outside the app.
pub fn android_app_language() -> Option<String> {
    let bridge = get(&window().into(), "AndroidHomecam");
    if bridge.is_undefined() || bridge.is_null() {
        return None;
    }
    let f = get(&bridge, "appLanguage").dyn_into::<js_sys::Function>().ok()?;
    f.call0(&bridge).ok()?.as_string()
}

/// The phone's system language tags from the Android app, or `None` outside the app.
pub fn android_system_language() -> Option<String> {
    let bridge = get(&window().into(), "AndroidHomecam");
    if bridge.is_undefined() || bridge.is_null() {
        return None;
    }
    let f = get(&bridge, "systemLanguage").dyn_into::<js_sys::Function>().ok()?;
    f.call0(&bridge).ok()?.as_string()
}

/// Ask the Android app shell to switch its per-app locale (`None` = follow the phone).
pub fn android_set_language(code: Option<&str>) -> bool {
    let bridge = get(&window().into(), "AndroidHomecam");
    if bridge.is_undefined() || bridge.is_null() {
        return false;
    }
    let Ok(f) = get(&bridge, "setLanguage").dyn_into::<js_sys::Function>() else { return false };
    f.call1(&bridge, &JsValue::from_str(code.unwrap_or(""))).ok().and_then(|v| v.as_bool()).unwrap_or(false)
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
    pub fn new(ms: i32, f: impl FnMut() + 'static) -> Self {
        let f = Closure::<dyn FnMut()>::new(f);
        let id = window().set_interval_with_callback_and_timeout_and_arguments_0(f.as_ref().unchecked_ref(), ms).expect("setInterval");
        Self { id, _f: f }
    }
}

impl Drop for Interval {
    fn drop(&mut self) {
        window().clear_interval_with_handle(self.id);
    }
}

/// `fetch` returning the body as text; errors on HTTP failures.
pub async fn fetch_text(url: &str, post_json: Option<&str>) -> Res<String> {
    let (status, text) = fetch_status(url, post_json).await?;
    if !(200..300).contains(&status) {
        return Err(if text.is_empty() { fill(w().errors.util_http, &[("status", &status)]) } else { text });
    }
    Ok(text)
}

/// Does `url` answer within 3 s? (Any answer counts: a name that doesn't resolve, or a
/// certificate the browser refuses, doesn't.)
pub async fn reachable(url: &str) -> bool {
    let init = web_sys::RequestInit::new();
    set(&init, "mode", "no-cors");
    let ask = Box::pin(wait_any(window().fetch_with_str_and_init(&format!("{}/api/status", url.trim_end_matches('/')), &init)));
    match futures::future::select(ask, Box::pin(sleep(3000))).await {
        futures::future::Either::Left((r, _)) => r.is_ok(),
        futures::future::Either::Right(_) => false,
    }
}

/// On the home Wi-Fi: the pages of the home's other computers, for when this page's one is off.
const OTHERS: &str = "hc_computers";

/// Remember those a browser may go to from here (as secure as this page).
pub fn keep_others<'a>(urls: impl Iterator<Item = &'a String>) {
    let here = window().location();
    let (origin, scheme) = (here.origin().unwrap_or_default(), here.protocol().unwrap_or_default());
    let mut urls: Vec<&String> = urls.filter(|u| u.starts_with(&format!("{scheme}//")) && **u != origin).collect();
    urls.dedup();
    local_set(OTHERS, &serde_json::to_string(&urls).unwrap_or_default());
}

pub fn others() -> Vec<String> {
    local_get(OTHERS).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// `fetch` with an explicit HTTP method and optional JSON body; errors only when no answer came.
pub async fn fetch_method(method: &str, url: &str, json_body: Option<&str>) -> Res<(u16, String)> {
    let init = web_sys::RequestInit::new();
    init.set_method(method);
    if let Some(body) = json_body {
        init.set_body(&JsValue::from_str(body));
        let h = web_sys::Headers::new().map_err(msg)?;
        h.set("content-type", "application/json").map_err(msg)?;
        init.set_headers(&h);
    }
    let r: web_sys::Response = wait(window().fetch_with_str_and_init(url, &init)).await?;
    if method != "GET" {
        crate::net::forget_me();
    }
    let text = wait_any(r.text().map_err(msg)?).await?.as_string().unwrap_or_default();
    Ok((r.status(), text))
}

/// `fetch` returning the status and the body as text; errors only when no answer came.
pub async fn fetch_status(url: &str, post_json: Option<&str>) -> Res<(u16, String)> {
    fetch_method(if post_json.is_some() { "POST" } else { "GET" }, url, post_json).await
}

/// The browser's IANA time zone (e.g. `America/Sao_Paulo`), or `UTC` if unavailable.
pub fn browser_tz() -> String {
    let opts = js_sys::Intl::DateTimeFormat::new(&js_sys::Array::new(), &js_sys::Object::new()).resolved_options();
    get(&opts, "timeZone").as_string().filter(|s| !s.is_empty()).unwrap_or_else(|| "UTC".into())
}

/// Download a UTF-8 JSON string as a file.
pub fn download_json(filename: &str, content: &str) {
    let bridge = get(&window().into(), "AndroidHomecam");
    if !bridge.is_undefined()
        && !bridge.is_null()
        && let Ok(f) = get(&bridge, "saveText").dyn_into::<js_sys::Function>()
    {
        let _ = f.call3(&bridge, &JsValue::from_str(filename), &JsValue::from_str("application/json"), &JsValue::from_str(content));
        return;
    }
    let parts = js_sys::Array::of1(&JsValue::from_str(content));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type("application/json");
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts) else { return };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else { return };
    save(&url, filename);
    let _ = web_sys::Url::revoke_object_url(&url);
}

/// Copy text to the clipboard if supported by the browser.
pub fn copy_text(text: &str) {
    let video = get(&window().navigator(), "clipboard");
    if !video.is_undefined() {
        call(&video, "writeText", &JsValue::from_str(text));
    }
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
    let Some(a) = window().document().and_then(|d| d.create_element("a").ok()) else { return };
    let _ = a.set_attribute("href", url);
    let _ = a.set_attribute("download", name);
    call(&a, "click", &JsValue::UNDEFINED);
}

/// Call `o.name(arg)` if `o` has such a method; false if it hasn't, or it threw.
pub fn call(o: &JsValue, name: &str, arg: &JsValue) -> bool {
    get(o, name).dyn_into::<js_sys::Function>().is_ok_and(|f| f.call1(o, arg).is_ok())
}

/// A browser observer (`IntersectionObserver`, `ResizeObserver`) of some elements, with its
/// callback; it stops when dropped.
pub struct Observer {
    obs: JsValue,
    _f: Closure<dyn FnMut(js_sys::Array)>,
}

impl Observer {
    /// `kind` with `options`, watching `els`; `f` gets the entries.
    pub fn new(kind: &str, options: &JsValue, els: &[&web_sys::Element], f: impl FnMut(js_sys::Array) + 'static) -> Option<Self> {
        let f = Closure::<dyn FnMut(js_sys::Array)>::new(f);
        let ctor = get(&js_sys::global(), kind).dyn_into::<js_sys::Function>().ok()?;
        let obs = Reflect::construct(&ctor, &js_sys::Array::of2(f.as_ref(), options)).ok()?;
        for e in els {
            call(&obs, "observe", e);
        }
        Some(Self { obs, _f: f })
    }
}

impl Drop for Observer {
    fn drop(&mut self) {
        call(&self.obs, "disconnect", &JsValue::UNDEFINED);
    }
}

/// A `File` of these bytes, to hand to the share sheet.
pub fn file(bytes: &[u8], name: &str, mime: &str) -> Option<JsValue> {
    let ctor = get(&js_sys::global(), "File").dyn_into::<js_sys::Function>().ok()?;
    let opts = js_sys::Object::new();
    set(&opts, "type", mime);
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    Reflect::construct(&ctor, &js_sys::Array::of3(&parts, &name.into(), &opts)).ok()
}

fn share_data(files: &[JsValue], title: &str) -> JsValue {
    let d = js_sys::Object::new();
    set(&d, "files", files.iter().collect::<js_sys::Array>());
    if !title.is_empty() {
        set(&d, "title", title);
    }
    d.into()
}

/// This page is inside the Android app. Google Play lets an app sell only through Play, and not
/// point to another way to pay: there, nothing speaks of buying, renewing or upgrading a plan.
pub fn in_app() -> bool {
    let bridge = get(&window().into(), "AndroidHomecam");
    !bridge.is_undefined() && !bridge.is_null()
}

/// Settings: in the Android app by the address its own tab opens, so that tab lights up.
pub fn settings_url() -> &'static str {
    or_in_app("/settings", "/account")
}

/// What to say in a browser, and what in the Android app ([`in_app`]).
pub fn or_in_app(browser: &'static str, app: &'static str) -> &'static str {
    if in_app() { app } else { browser }
}

/// The Android app's own share sheet: its web view has none.
fn app_share() -> Option<(JsValue, js_sys::Function)> {
    if !in_app() {
        return None;
    }
    let bridge = get(&window().into(), "AndroidHomecam");
    let f = get(&bridge, "shareBase64").dyn_into::<js_sys::Function>().ok()?;
    Some((bridge, f))
}

/// A file's bytes as base64, and its name and type.
async fn base64(file: &JsValue) -> Res<[JsValue; 3]> {
    let read = js_sys::Function::new_with_args(
        "f",
        "return new Promise(function(ok,no){var r=new FileReader();r.onload=function(){var s=String(r.result);ok(s.slice(s.indexOf(',')+1));};r.onerror=function(){no(r.error);};r.readAsDataURL(f);});",
    );
    let bytes = wait_any(read.call1(&JsValue::NULL, file).map_err(msg)?).await?;
    Ok([get(file, "name"), get(file, "type"), bytes])
}

/// This browser can hand these files to the system's share sheet (phones, mostly).
pub fn can_share(files: &[JsValue]) -> bool {
    if files.len() == 1 && app_share().is_some() {
        return true;
    }
    let nav = window().navigator();
    let Ok(f) = get(&nav, "canShare").dyn_into::<js_sys::Function>() else { return false };
    !files.is_empty() && f.call1(&nav, &share_data(files, "")).ok().and_then(|v| v.as_bool()).unwrap_or(false)
}

/// Open the share sheet with these files (call it from a click: browsers require one).
pub async fn share(files: &[JsValue], title: &str) -> Res<()> {
    if let ([file], Some((bridge, f))) = (files, app_share()) {
        let [name, mime, bytes] = base64(file).await?;
        return f.apply(&bridge, &js_sys::Array::of4(&name, &mime, &bytes, &title.into())).map(|_| ()).map_err(msg);
    }
    let nav = window().navigator();
    let f = get(&nav, "share").dyn_into::<js_sys::Function>().map_err(|_| w().errors.util_this_browser_cannot_share_files)?;
    let p = f.call1(&nav, &share_data(files, title)).map_err(msg)?;
    wait_any(p).await.map(|_| ())
}

/// A file name from a label and a time: letters and digits kept, the rest as '-'.
pub fn file_name(label: &str, when: &str, ext: &str) -> String {
    let clean = |s: &str| s.chars().map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect::<String>();
    format!("{}-{}.{ext}", clean(label).trim_matches('-'), clean(when))
}
