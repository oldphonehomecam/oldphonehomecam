//! Asks whoever serves this page.

use crate::adapters::clock::sleep;
use crate::adapters::js::{msg, set, wait, wait_any};
use crate::adapters::me::forget_me;
use crate::adapters::page::window;
use crate::adapters::texts::texts;
use crate::models::res::Res;
use wasm_bindgen::prelude::*;

/// `fetch` returning the body as text; errors on HTTP failures.
pub async fn fetch_text(url: &str, post_json: Option<&str>) -> Res<String> {
    let (status, text) = fetch_status(url, post_json).await?;
    if !(200..300).contains(&status) {
        return Err(if text.is_empty() { (texts().http)(status) } else { text });
    }
    Ok(text)
}

/// Does `url` answer within 3 s? (Any answer counts: a name that doesn't resolve, or a
/// certificate the browser refuses, doesn't.)
pub async fn reachable(url: &str) -> bool {
    let init = web_sys::RequestInit::new();
    set(&init, "mode", "no-cors");
    let ask = Box::pin(wait_any(
        window().fetch_with_str_and_init(&format!("{}/api/status", url.trim_end_matches('/')), &init),
    ));
    match futures::future::select(ask, Box::pin(sleep(3000))).await {
        futures::future::Either::Left((r, _)) => r.is_ok(),
        futures::future::Either::Right(_) => false,
    }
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
        forget_me();
    }
    let text = wait_any(r.text().map_err(msg)?).await?.as_string().unwrap_or_default();
    Ok((r.status(), text))
}

/// `fetch` returning the status and the body as text; errors only when no answer came.
pub async fn fetch_status(url: &str, post_json: Option<&str>) -> Res<(u16, String)> {
    fetch_method(if post_json.is_some() { "POST" } else { "GET" }, url, post_json).await
}
