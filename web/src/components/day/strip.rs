//! The strip of days, with a calendar for any other.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_times::day_ms;
use crate::actions::day::day_videos::DayVideos;
use crate::actions::day::strip_days::strip_days;
use crate::actions::wording::dates::short_weekday;
use crate::actions::wording::days::day_label;
use crate::adapters::home_clock::{clock, stamp};
use crate::adapters::js;
use crate::components::icon;
use crate::locales::w;
use domain::Ms;
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};

/// The last days, today at the end, and any other through the calendar. `go`: the chosen day's
/// midnight.
#[component]
pub(crate) fn DayStrip(d: DayVideos, go: Callback<Ms>) -> impl IntoView {
    let tz = d.tz();
    let today = Memo::new(move |_| d.today());
    let days = strip_days(d, today);
    let row = NodeRef::<leptos::html::Div>::new();
    keep_in_view(d, days, row);
    let input = NodeRef::<leptos::html::Input>::new();
    let pick = move |_| {
        if let Some(i) = input.get_untracked()
            && !js::call(&i, "showPicker", &JsValue::UNDEFINED)
        {
            let _ = i.focus();
            i.click();
        }
    };
    let chosen = {
        let tz = tz.clone();
        move |e: leptos::ev::Event| {
            if let Some(day) = day_ms(&event_target_value(&e), &tz) {
                go.run(day.min(today.get_untracked()));
            }
        }
    };
    let ymd = {
        let tz = tz.clone();
        move |ms: Ms| stamp(ms, &tz, false)
    };
    let (max, value) = (ymd.clone(), ymd);
    view! {
        <nav class="week" aria-label=w().day.days>
            <button class="bare day cal" aria-label=w().day.pick_a_date title=w().day.pick_a_date on:click=pick>{icon::calendar()}</button>
            <input type="date" class="datepick" tabindex="-1" aria-hidden="true" node_ref=input max=move || max(today.get()) prop:value=move || value(d.day.get()) on:change=chosen />
            <div class="days" node_ref=row on:keydown=|e| next_day(&e)>
                <For each=move || days.get() key=|d| *d let:day>
                    {
                        let on = move || d.day.get() == day;
                        let [_, _, date, ..] = clock(day, &tz);
                        let name = { let tz = tz.clone(); move || if day == today.get() { w().dates.date_today.to_string() } else { short_weekday(day, &tz).to_string() } };
                        let label = { let tz = tz.clone(); move || day_label(day, &tz, d.ctx.now.get(), false) };
                        view! {
                            <button class="bare day" aria-current=move || on().then_some("date") aria-label=label tabindex=move || if on() { 0 } else { -1 } on:click=move |_| go.run(day)>
                                <span>{name}</span><b>{date}</b>
                            </button>
                        }
                    }
                </For>
            </div>
        </nav>
    }
}

/// The chosen day in view, today when it's today.
pub(crate) fn keep_in_view(d: DayVideos, days: Memo<Vec<Ms>>, row: NodeRef<leptos::html::Div>) {
    Effect::new(move |_| {
        d.day.track();
        days.track();
        request_animation_frame(move || {
            let Some(row) = row.try_get_untracked().flatten() else {
                return;
            };
            if let Ok(Some(on)) = row.query_selector("[aria-current]")
                && let Ok(on) = on.dyn_into::<web_sys::HtmlElement>()
            {
                row.set_scroll_left(
                    f64::from(on.offset_left() - (row.client_width() - on.offset_width()) * 3 / 4) as _,
                );
            }
        });
    });
}

/// One stop for the Tab key; the arrows go to the others.
pub(crate) fn next_day(e: &leptos::ev::KeyboardEvent) {
    let Some(el) = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else {
        return;
    };
    let to = match e.key().as_str() {
        "ArrowLeft" => el.previous_element_sibling(),
        "ArrowRight" => el.next_element_sibling(),
        _ => return,
    };
    e.prevent_default();
    if let Some(to) = to.and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) {
        let _ = to.focus();
    }
}
