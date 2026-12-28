//! What this browser last saw, shown at once when the app opens and read again behind it: the
//! account, the homes, their recaps and lists of videos. Words and numbers only, no picture or
//! video. Log-out forgets it.

use crate::adapters::{clock, page};
use domain::Ms;
use serde::Serialize;
use serde::de::DeserializeOwned;

pub(crate) const PRE: &str = "hc_seen:";
/// days (recaps and lists of videos) start with this: only the newest [`DAYS`] stay
pub(crate) const DAY: &str = "hc_seen:day:";
pub(crate) const DAYS: usize = 24;
/// older than this goes, the next time the app opens
pub(crate) const KEEP: Ms = 7 * 86_400_000;

pub(crate) fn storage() -> Option<web_sys::Storage> {
    page::window().local_storage().ok().flatten()
}

pub(crate) fn keys(s: &web_sys::Storage, pre: &str) -> Vec<String> {
    (0..s.length().unwrap_or(0))
        .filter_map(|i| s.key(i).ok().flatten())
        .filter(|k| k.starts_with(pre))
        .collect()
}

/// When an entry was kept, and what it says (`<ms> <json>`).
pub(crate) fn parts(v: &str) -> Option<(Ms, &str)> {
    let (at, json) = v.split_once(' ')?;
    Some((at.parse().ok()?, json))
}

/// What was kept under `key`, and when.
pub fn get<T: DeserializeOwned>(key: &str) -> Option<(Ms, T)> {
    let v = storage()?.get_item(&format!("{PRE}{key}")).ok()??;
    let (at, json) = parts(&v)?;
    (clock::now_ms() - at < KEEP).then(|| serde_json::from_str(json).ok().map(|v| (at, v)))?
}

pub fn put<T: Serialize>(key: &str, v: &T) {
    let (Some(s), Ok(json)) = (storage(), serde_json::to_string(v)) else {
        return;
    };
    let (key, v) = (format!("{PRE}{key}"), format!("{} {json}", clock::now_ms()));
    if s.set_item(&key, &v).is_err() {
        // full: the days go, the newest is kept if it fits now
        remove(&s, &keys(&s, DAY));
        let _ = s.set_item(&key, &v);
    }
    if key.starts_with(DAY) {
        let mut days: Vec<(Ms, String)> = keys(&s, DAY)
            .into_iter()
            .map(|k| {
                (
                    s.get_item(&k)
                        .ok()
                        .flatten()
                        .and_then(|v| parts(&v).map(|p| p.0))
                        .unwrap_or(0),
                    k,
                )
            })
            .collect();
        if days.len() > DAYS {
            days.sort();
            let old: Vec<String> = days.drain(..days.len() - DAYS).map(|d| d.1).collect();
            remove(&s, &old);
        }
    }
}

pub(crate) fn remove(s: &web_sys::Storage, keys: &[String]) {
    for k in keys {
        let _ = s.remove_item(k);
    }
}

/// Drop what is too old to show.
pub fn prune() {
    let Some(s) = storage() else { return };
    let now = clock::now_ms();
    let old = |k: &String| {
        s.get_item(k)
            .ok()
            .flatten()
            .and_then(|v| parts(&v).map(|p| p.0))
            .is_none_or(|at| now - at >= KEEP)
    };
    remove(&s, &keys(&s, PRE).into_iter().filter(old).collect::<Vec<_>>());
}

/// Logged out, or somebody else logged in.
pub fn clear() {
    if let Some(s) = storage() {
        remove(&s, &keys(&s, PRE));
    }
}

/// A home's recap of a day.
pub fn recap_key(home_id: &str, day: &str) -> String {
    format!("day:recap:{home_id}:{day}")
}

/// A home's videos of the day that starts at `day`, all its cameras'.
pub fn videos_key(home_id: &str, day: Ms) -> String {
    format!("day:all:{home_id}:{day}")
}
