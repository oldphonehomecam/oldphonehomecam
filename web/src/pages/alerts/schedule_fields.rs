//! Schedule fields: 24/7 vs time window, Mon-Sun day chips, start/end time, midnight wrap hint.

use leptos::prelude::*;

use crate::locales::w;
use crate::models::alerts_form::RuleFormState;
use crate::services::alerts_form::parse_hhmm;

const DAY_LABELS: [(u8, &str); 7] = [(0, "M"), (1, "T"), (2, "W"), (3, "T"), (4, "F"), (5, "S"), (6, "S")];

#[component]
pub(crate) fn ScheduleFields(f: RwSignal<RuleFormState>) -> impl IntoView {
    let a = &w().alerts;
    let wraps = move || {
        f.with(|s| {
            s.use_schedule
                && parse_hhmm(&s.start_hhmm)
                    .zip(parse_hhmm(&s.end_hhmm))
                    .is_some_and(|(a, b)| a > b)
        })
    };
    view! {
        <div class="alert-checks">
            <label>
                <input type="checkbox"
                    prop:checked=move || f.with(|s| s.use_schedule)
                    on:change=move |e| f.update(|s| s.use_schedule = event_target_checked(&e)) />
                {a.schedule_window}
            </label>
        </div>
        <Show when=move || f.with(|s| s.use_schedule)>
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
