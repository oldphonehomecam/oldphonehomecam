//! Data types and HTTP calls for scoped MCP tokens (`/api/me/mcp-tokens`).

use crate::actions::wording::reasons::reason;
use crate::adapters::http;
use crate::locales::{fill, w};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;
use serde_json::json;

pub(crate) const MAX_ACTIVE_TOKENS: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct McpTokenRow {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) allow_pair: bool,
    pub(crate) created_at: u64,
    pub(crate) last_used_at: Option<u64>,
    pub(crate) revoked_at: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct CreatedMcpToken {
    pub(crate) token: String,
}

pub(crate) fn load_tokens(list: RwSignal<Vec<McpTokenRow>>, busy: RwSignal<bool>, err: RwSignal<String>) {
    busy.set(true);
    err.set(String::new());
    spawn_local(async move {
        match http::read::<Vec<McpTokenRow>>("GET", "/api/me/mcp-tokens", None).await {
            Ok(rows) => {
                let active = rows.into_iter().filter(|r| r.revoked_at.is_none()).collect();
                let _ = list.try_set(active);
            }
            Err(_) => {
                let _ = err.try_set(w().mcp.load_failed.to_string());
            }
        }
        let _ = busy.try_set(false);
    });
}

pub(crate) fn create_token(
    label: String,
    allow_pair: bool,
    busy: RwSignal<bool>,
    err: RwSignal<String>,
    created: RwSignal<Option<String>>,
    on_done: Callback<()>,
) {
    busy.set(true);
    err.set(String::new());
    spawn_local(async move {
        let body = json!({ "label": label, "allow_pair": allow_pair });
        match http::read::<CreatedMcpToken>("POST", "/api/me/mcp-tokens", Some(body)).await {
            Ok(res) => {
                let _ = created.try_set(Some(res.token));
                on_done.run(());
            }
            Err(e) => {
                let _ = err.try_set(fill(w().mcp.create_failed, &[("reason", &reason(&e))]));
            }
        }
        let _ = busy.try_set(false);
    });
}

pub(crate) fn revoke_token(
    id: String,
    busy: RwSignal<bool>,
    err: RwSignal<String>,
    asked: RwSignal<Option<String>>,
    on_done: Callback<()>,
) {
    busy.set(true);
    err.set(String::new());
    spawn_local(async move {
        let url = format!("/api/me/mcp-tokens/{id}");
        match http::ask("DELETE", &url, None).await {
            Ok(_) => {
                let _ = asked.try_set(None);
                on_done.run(());
            }
            Err(e) => {
                let _ = err.try_set(fill(w().mcp.revoke_failed, &[("reason", &reason(&e))]));
            }
        }
        let _ = busy.try_set(false);
    });
}
