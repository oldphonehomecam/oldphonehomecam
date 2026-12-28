//! Pictures by hash, fetched once, and each camera's newest one.

use crate::adapters::object_url::blob_url;
use crate::adapters::store::client::Client;
use crate::models::res::Res;
use crate::services::one_download::{Downloads, Turn};
use domain::Ms;
use leptos::prelude::*;
use std::collections::HashMap;
use std::rc::Rc;

/// The page's connection with its store (none until connected).
pub(crate) type ClientSig = RwSignal<Option<Rc<Client>>, LocalStorage>;

/// Pictures by hash, as object URLs, and each camera's newest one (its card's).
#[derive(Clone, Copy)]
pub(crate) struct Pics {
    pub(crate) by_hash: StoredValue<HashMap<String, String>, LocalStorage>,
    /// newest still hash per camera id (so superseded card blob URLs can be revoked cleanly)
    pub(crate) latest_hash: StoredValue<HashMap<String, String>, LocalStorage>,
    /// by camera id: its URL and when it was taken
    pub latest: RwSignal<HashMap<String, (String, Ms)>>,
    /// pictures on their way: asked again meanwhile, they come once
    pub(crate) on_the_way: StoredValue<Downloads<Res<String>>, LocalStorage>,
}

impl Pics {
    pub(crate) fn new() -> Self {
        Self {
            by_hash: StoredValue::new_local(HashMap::new()),
            latest_hash: StoredValue::new_local(HashMap::new()),
            latest: RwSignal::new(HashMap::new()),
            on_the_way: StoredValue::new_local(Downloads::new()),
        }
    }

    pub(crate) async fn url_res(self, c: &Client, hash: &str) -> Res<String> {
        loop {
            if let Some(u) = self.by_hash.with_value(|m| m.get(hash).cloned()) {
                return Ok(u);
            }
            match self.on_the_way.with_value(|d| d.ask(hash)) {
                Turn::Download(ticket) => {
                    let u = self.download(c, hash).await;
                    ticket.finish(&u);
                    return u;
                }
                // the one downloading it gave up: ask again
                Turn::Wait(answer) => {
                    if let Ok(u) = answer.await {
                        return u;
                    }
                }
            }
        }
    }

    async fn download(self, c: &Client, hash: &str) -> Res<String> {
        let b = c.fetch(hash).await?;
        let u = blob_url(&b, "image/jpeg").ok_or_else(|| "cannot make image".to_string())?;
        self.by_hash.update_value(|m| {
            m.insert(hash.into(), u.clone());
        });
        Ok(u)
    }

    pub(crate) async fn url(self, c: &Client, hash: &str) -> Option<String> {
        self.url_res(c, hash).await.ok()
    }

    /// Record a camera's latest still URL and revoke any superseded still URL for that camera.
    pub(crate) fn replace_latest(self, camera_id: &str, hash: &str, url: &str, at: Ms) {
        let old_hash = self.latest_hash.try_update_value(|m| {
            let prev = m.insert(camera_id.to_string(), hash.to_string());
            prev.filter(|p| p != hash)
        });
        self.latest.try_update(|m| {
            m.insert(camera_id.to_string(), (url.to_string(), at));
        });
        if let Some(Some(prev_h)) = old_hash {
            let still_used = self
                .latest_hash
                .try_with_value(|m| m.values().any(|v| v == &prev_h))
                .unwrap_or(false);
            if !still_used && let Some(Some(old_url)) = self.by_hash.try_update_value(|m| m.remove(&prev_h)) {
                let _ = web_sys::Url::revoke_object_url(&old_url);
            }
        }
    }

    /// Let every picture go (on log-out).
    pub(crate) fn revoke_all(self) {
        self.latest.try_update(HashMap::clear);
        self.latest_hash.try_update_value(HashMap::clear);
        if let Some(map) = self.by_hash.try_update_value(std::mem::take) {
            for (_, u) in map {
                let _ = web_sys::Url::revoke_object_url(&u);
            }
        }
    }
}
