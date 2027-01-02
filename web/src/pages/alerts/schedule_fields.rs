//! Schedule fields: Always 24/7, Time window (Mon-Sun + start/end + midnight wrap), or Only when Away.

use leptos::prelude::*;

use crate::locales::w;
use crate::models::alerts_form::RuleFormState;
use crate::services::alerts_form::parse_hhmm;

const DAY_LABELS: [(u8, &str); 7] = [(0, "M"), (1, "T"), (2, "W"), (3, "T"), (4, "F"), (5, "S"), (6, "S")];

#[component]
pub(crate) fn ScheduleFields(f: RwSignal<RuleFormState>) -> impl IntoView {
    let a = &w().alerts;
    let is_checkin = move || f.with(|s| s.kind == "inactivity" && s.inact_mode == "window_checkin");
    let mode_val = move || {
        f.with(|s| {
            if s.only_when_away && !is_checkin() {
                "away"
            } else if s.use_schedule || is_checkin() {
                "window"
            } else {
                "always"
            }
        })
    };
    let on_mode = move |v: String| {
        f.update(|s| match v.as_str() {
            "away" => {
                s.use_schedule = false;
                s.only_when_away = true;
                s.active_when_away = true;
            }
            "window" => {
                s.use_schedule = true;
                s.only_when_away = false;
            }
            _ => {
                s.use_schedule = false;
                s.only_when_away = false;
            }
        });
    };
    let wraps = move || {
        f.with(|s| {
            !s.only_when_away
                && (s.use_schedule || is_checkin())
                && parse_hhmm(&s.start_hhmm)
                    .zip(parse_hhmm(&s.end_hhmm))
                    .is_some_and(|(a, b)| a > b)
        })
    };
    view! {
        <div class="field">
            <select prop:value=mode_val on:change=move |e| on_mode(event_target_value(&e))>
                <option value="window">{a.schedule_window}</option>
                <option value="always" disabled=is_checkin>{a.schedule_always}</option>
                <option value="away" disabled=is_checkin>{a.schedule_away_only}</option>
            </select>
        </div>
        <Show when=move || f.with(|s| (!s.only_when_away && s.use_schedule) || is_checkin())>
            <div class="alert-days">
                {DAY_LABELS.into_iter().map(|(bit, lbl)| {
                    let on = move || f.with(|s| (s.days & (1 << bit)) != 0);
                    view! {
                        <button type="button" class:on=on on:click=move |_| f.update(|s| s.days ^= 1 << bit)>
                            {lbl}
                        </button>
                    }
                }).collect_view()}
            </div>
            <div class="alert-row-pair">
                <input type="time" prop:value=move || f.with(|s| s.start_hhmm.clone())
                    on:input=move |e| f.update(|s| s.start_hhmm = event_target_value(&e)) />
                <input type="time" prop:value=move || f.with(|s| s.end_hhmm.clone())
                    on:input=move |e| f.update(|s| s.end_hhmm = event_target_value(&e)) />
            </div>
            <Show when=wraps><p class="hint">{a.crosses_midnight}</p></Show>
        </Show>
    }
}
