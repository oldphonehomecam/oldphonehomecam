//! The page of a day, over the first one: which home and day it shows, and its address.

use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::address::{address, hash};
use crate::adapters::page;
use crate::adapters::page::focus_soon;
use crate::models::want::Want;
use crate::services::day_words::parse_day;
use leptos::prelude::*;

/// The day page over the first one: which home and day it shows, and the day an address asks for until
/// its home shows.
#[derive(Clone, Copy)]
pub(crate) struct Recaps {
    pub open: RwSignal<Option<(HomeCtx, String)>>,
    /// only this camera's videos
    pub only: RwSignal<Option<String>>,
    /// opens a camera, or a video, over it
    pub opens: StoredValue<Option<Callback<(HomeCtx, Want)>>>,
    /// the page has a history entry this page pushed (Back closes it)
    pub(crate) pushed: StoredValue<bool>,
    /// (home, day, camera) from the address
    pub(crate) wanted: RwSignal<Option<DayAsked>>,
    /// play the day's film as soon as the page shows
    pub(crate) play: StoredValue<bool>,
    /// where the first page was
    pub(crate) scroll: StoredValue<f64>,
}

/// The day page's address: its home, day, and camera.
pub(crate) type DayAsked = (Option<String>, String, Option<String>);

pub(crate) fn day_address() -> Option<DayAsked> {
    let (mut home, mut day, mut only) = (None, None, None);
    for part in hash().trim_start_matches('#').split('&') {
        match part.split_once('=') {
            Some(("recap", v)) if parse_day(v).is_some() => day = Some(v.to_string()),
            Some(("home", v)) if !v.is_empty() => home = Some(v.to_string()),
            Some(("only", v)) if !v.is_empty() => only = Some(v.to_string()),
            _ => {}
        }
    }
    Some((home, day?, only))
}

pub(crate) fn day_url(home_id: &str, day: &str, only: Option<&str>) -> String {
    format!(
        "#recap={day}&home={home_id}{}",
        only.map_or_default(|c| format!("&only={c}"))
    )
}

impl Recaps {
    pub(crate) fn new() -> Self {
        let r = Self {
            open: RwSignal::new(None),
            only: RwSignal::new(None),
            opens: StoredValue::new(None),
            pushed: StoredValue::new(false),
            wanted: RwSignal::new(day_address()),
            play: StoredValue::new(false),
            scroll: StoredValue::new(0.0),
        };
        // back and forward: the page follows the address; under a camera's view it stays as it is
        let popped = window_event_listener(leptos::ev::popstate, move |_| match day_address() {
            None if address().is_some() => {}
            None => {
                if r.open.with_untracked(Option::is_some) {
                    r.open.set(None);
                    r.pushed.set_value(false);
                    let y = r.scroll.get_value();
                    request_animation_frame(move || page::window().scroll_to_with_x_and_y(0.0, y));
                    focus_soon("#page-title");
                }
            }
            Some((home, day, only)) => match r.open.get_untracked() {
                Some((h, was)) if home.as_ref().is_none_or(|s| h.info.with_untracked(|x| &x.id == s)) => {
                    if was != day {
                        r.open.set(Some((h, day)));
                    }
                    if r.only.get_untracked() != only {
                        r.only.set(only);
                    }
                }
                _ => {
                    r.pushed.set_value(true);
                    r.wanted.set(Some((home, day, only)));
                }
            },
        });
        on_cleanup(move || popped.remove());
        r
    }
}
