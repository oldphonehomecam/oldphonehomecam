//! Asks the server for the account.

use crate::adapters::http;
use crate::models::refusal::Refusal;
use serde_json::Value;

/// Ask the server; anything but 200 is a refusal, logged with its words.
pub(crate) async fn request(method: &str, url: &str, body: Option<Value>) -> Result<String, Refusal> {
    let body = body.map(|b| b.to_string());
    match http::fetch_method(method, url, body.as_deref()).await {
        Ok((200, text)) => Ok(text),
        Ok((status, text)) => {
            leptos::logging::log!("{method} {url}: {status} {text}");
            Err(Refusal { status, body: text })
        }
        Err(e) => {
            leptos::logging::log!("{method} {url}: {e}");
            Err(Refusal { status: 0, body: e })
        }
    }
}
