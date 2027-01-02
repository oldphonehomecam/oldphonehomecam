//! 30-day alert history feed with authenticated pictures, video deep links, and false-alarm feedback.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::actions::alerts_api;
use crate::adapters::home_clock::{clock, stamp};
use crate::locales::w;
use crate::models::alerts::AlertEventItem;

#[component]
pub(crate) fn HistoryTab(
    home_id: Signal<String>,
    tz: Signal<String>,
    is_owner: Signal<bool>,
    events: RwSignal<Vec<AlertEventItem>>,
    has_more: RwSignal<bool>,
    err: RwSignal<Option<String>>,
) -> impl IntoView {
    let loading = RwSignal::new(false);
    let load_more = move |_| {
        let Some(before) = events.with_untracked(|v| v.last().map(|e| e.fired_at)) else {
            return;
        };
        let hid = home_id.get_untracked();
        loading.set(true);
        spawn_local(async move {
            match alerts_api::load_events(&hid, Some(before)).await {
                Ok(more) => {
                    has_more.set(more.len() >= 30);
                    events.update(|v| v.extend(more));
                }
                Err(_) => err.set(Some(w().alerts.load_failed.into())),
            }
            loading.set(false);
        });
    };
    let toggle_false = move |ev_id: String, current: bool| {
        let hid = home_id.get_untracked();
        spawn_local(async move {
            if alerts_api::set_feedback(&hid, &ev_id, !current).await.is_ok() {
                events.update(|list| {
                    if let Some(item) = list.iter_mut().find(|e| e.id == ev_id) {
                        item.false_alarm = !current;
                    }
                });
            }
        });
    };
    let a = &w().alerts;
    view! {
        <Show when=move || events.with(Vec::is_empty)>
            <p class="hint">{a.empty_history}</p>
        </Show>
        <For each=move || events.get() key=|e| (e.id.clone(), e.false_alarm) let:ev>
            {move || {
                let is_urgent = ev.urgency == "urgent";
                let day = stamp(ev.fired_at, &tz.get(), false);
                let [_, _, _, h, m, _] = clock(ev.fired_at, &tz.get());
                let when = format!("{day} {h:02}:{m:02}");
                let pic_url = ev.primary_picture_hash.as_ref().map(|_| format!("/api/alerts/{}/picture", ev.id));
                let watch_link = ev.details.matches.first().and_then(|m| {
                    m.recording_id.as_ref().map(|r| format!("/watch#camera={}&day={day}&video={r}", m.camera_id))
                });
                let had_match_without_rec = !ev.details.matches.is_empty() && watch_link.is_none() && ev.details.health_kind.is_none();
                let (ev_id, false_now) = (StoredValue::new(ev.id.clone()), ev.false_alarm);
                view! {
                    <article class="alert-card">
                        <div class="alert-card-head">
                            <strong>{ev.rule_name.clone()}</strong>
                            <span class="hint">{when}</span>
                            <span class="alert-pill" class:urgent=is_urgent>
                                {if is_urgent { a.urgency_urgent } else { a.urgency_normal }}
                            </span>
                        </div>
                        <p>{ev.summary.clone()}</p>
                        {ev.details.offline_caveat.clone().map(|c| view! { <p class="alert-caveat">{c}</p> })}
                        {pic_url.map(|src| view! { <img class="alert-pic" src=src alt=ev.rule_name.clone() loading="lazy" /> })}
                        <div class="actions">
                            {watch_link.map(|href| view! { <a class="button secondary" href=href>{a.watch_video}</a> })}
                            {had_match_without_rec.then(|| view! { <span class="hint">{a.recording_deleted}</span> })}
                            <Show when=move || is_owner.get()>
                                <button type="button" class="quiet" on:click=move |_| toggle_false(ev_id.get_value(), false_now)>
                                    {if false_now { a.marked_false } else { a.false_alarm }}
                                </button>
                            </Show>
                        </div>
                    </article>
                }
            }}
        </For>
        <Show when=move || has_more.get()>
            <button type="button" class="secondary" disabled=loading on:click=load_more>{a.load_more}</button>
        </Show>
    }
}
