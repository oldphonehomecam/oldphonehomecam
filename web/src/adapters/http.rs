//! Asks whoever serves this page.

use crate::adapters::clock::sleep;
use crate::adapters::js::{failure, set, wait, wait_any};
use crate::adapters::me::forget_me;
use crate::adapters::page::window;
use crate::models::failure::Failure;
use crate::models::res::Res;
use serde::de::DeserializeOwned;
use serde_json::Value;
use wasm_bindgen::prelude::*;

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

/// Ask, with a JSON body if there's one; the answer's text. What goes wrong is logged.
pub async fn ask(method: &str, url: &str, body: Option<Value>) -> Res<String> {
    ask_auth(method, url, body, None).await
}

/// Ask with an optional Bearer token.
pub async fn ask_auth(method: &str, url: &str, body: Option<Value>, bearer: Option<&str>) -> Res<String> {
    let answer = sent(method, url, body, bearer).await;
    if let Err(e) = &answer {
        leptos::logging::log!("{method} {url}: {e:?}");
    }
    answer
}

/// Ask, and read the answer.
pub async fn read<T: DeserializeOwned>(method: &str, url: &str, body: Option<Value>) -> Res<T> {
    Ok(serde_json::from_str(&ask(method, url, body).await?)?)
}

/// Ask with a Bearer token, and read the answer.
pub async fn read_auth<T: DeserializeOwned>(method: &str, url: &str, body: Option<Value>, bearer: &str) -> Res<T> {
    Ok(serde_json::from_str(&ask_auth(method, url, body, Some(bearer)).await?)?)
}

async fn sent(method: &str, url: &str, body: Option<Value>, bearer: Option<&str>) -> Res<String> {
    let init = web_sys::RequestInit::new();
    init.set_method(method);
    let h = web_sys::Headers::new().map_err(failure)?;
    if let Some(body) = body {
        init.set_body(&JsValue::from_str(&body.to_string()));
        h.set("content-type", "application/json").map_err(failure)?;
    }
    if let Some(tok) = bearer {
        h.set("authorization", &format!("Bearer {tok}")).map_err(failure)?;
    }
    init.set_headers(&h);
    let r: web_sys::Response = wait(window().fetch_with_str_and_init(url, &init))
        .await
        .map_err(|_| Failure::Unreachable)?;
    if method != "GET" {
        forget_me();
    }
    let text = wait_any(r.text().map_err(failure)?)
        .await
        .map_err(|_| Failure::Unreachable)?
        .as_string()
        .unwrap_or_default();
    if r.ok() {
        return Ok(text);
    }
    Err(serde_json::from_str(&text).map_or_else(|_| Failure::Http(r.status()), Failure::Refused))
}
