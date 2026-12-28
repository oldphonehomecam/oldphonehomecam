//! The browser's clock.

use crate::adapters::js::get;
use crate::adapters::page::window;
use js_sys::Promise;
use wasm_bindgen_futures::JsFuture;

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

/// The browser's IANA time zone (e.g. `America/Sao_Paulo`), or `UTC` if unavailable.
pub fn browser_tz() -> String {
    let opts = js_sys::Intl::DateTimeFormat::new(&js_sys::Array::new(), &js_sys::Object::new()).resolved_options();
    get(&opts, "timeZone")
        .as_string()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "UTC".into())
}
