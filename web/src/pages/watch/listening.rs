//! What keeps the first page current while it shows, and where it opens.

use crate::actions::recap::recaps::Recaps;
use crate::actions::state::ctx::Ctx;
use crate::adapters::address::{address, go, hash, param, uri_part};
use crate::adapters::interval::Interval;
use crate::adapters::page::visible;
use crate::adapters::scroll::scroll_to;
use crate::adapters::{clock, page};
use leptos::prelude::*;
use leptos::task::spawn_local;

/// `slow`: the first connection is taking a while.
pub(crate) fn after_a_while(slow: RwSignal<bool>) {
    spawn_local(async move {
        clock::sleep(1000).await;
        slow.try_set(true);
    });
}

/// What keeps the page current while it shows: the clock, and coming back to it.
pub(crate) struct Listening {
    pub(crate) ticker: StoredValue<Option<Interval>, LocalStorage>,
    pub(crate) visibility: WindowListenerHandle,
}

impl Listening {
    pub(crate) fn start(ctx: Ctx, recaps: Recaps) -> Self {
        let ticker = Interval::new(30_000, move || {
            ctx.now.try_set(clock::now_ms());
        });
        let ticker = StoredValue::new_local(Some(ticker));

        // Visibility-gated refresh: refresh immediately when returning to a stale tab
        let hidden_at = StoredValue::new(0i64);
        let visibility = window_event_listener_untyped("visibilitychange", move |_| {
            if visible() {
                ctx.now.set(clock::now_ms());
                ctx.vis_tick.try_update(|n| *n += 1);
                if ctx.connected.get_untracked() && clock::now_ms() - ctx.listed_at.get_untracked() >= 10_000 {
                    ctx.refresh();
                }
                // left for long: today starts at its top again
                if hidden_at.get_value() > 0
                    && clock::now_ms() - hidden_at.get_value() > 1_800_000
                    && address().is_none()
                    && recaps.open.with_untracked(Option::is_none)
                {
                    scroll_to(0.0);
                }
            } else {
                hidden_at.set_value(clock::now_ms());
            }
        });
        Self { ticker, visibility }
    }

    pub(crate) fn stop(self) {
        self.visibility.remove();
        self.ticker.set_value(None);
    }
}

/// An address with a home in it (the daily email's, an older link's): down to that home.
pub(crate) fn scroll_to_home(ctx: Ctx, several: Memo<bool>) {
    let h = hash();
    if let Some(rest) = h.strip_prefix("#alerts") {
        let hid = rest.split('&').find_map(|p| p.strip_prefix("home="));
        go(&hid.map_or_else(|| "/alerts".into(), |id| format!("/alerts?home_id={}", uri_part(id))));
    }
    let to_home = StoredValue::new(param("home_id").filter(|_| address().is_none()));
    Effect::new(move |_| {
        if !ctx.loaded.get() || !several.get() {
            return;
        }
        let Some(id) = to_home.get_value() else { return };
        if ctx.homes.with(|v| v.first().is_some_and(|s| s.id == id)) || ctx.fresh.get() {
            to_home.set_value(None);
        }
        request_animation_frame(move || {
            if let Some(el) = page::window().document().and_then(|d| {
                d.query_selector(&format!("section.home[data-home=\"{id}\"]"))
                    .ok()
                    .flatten()
            }) && el.previous_element_sibling().is_some_and(|e| e.class_name() == "home")
            {
                el.scroll_into_view();
            }
        });
    });
}
