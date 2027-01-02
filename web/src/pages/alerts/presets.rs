//! Opinionated alert preset cards (empty state) and quick preset chip strip (inside new rule form).

use leptos::prelude::*;

use crate::locales::alerts::Alerts;
use crate::locales::w;
use crate::models::alerts::{AlertRuleItem, AlertsOverview};
use crate::models::alerts_form::RuleFormState;
use crate::services::alerts_form::fmt_hhmm;
use crate::services::alerts_presets::{PresetId, available_presets, build_preset, preset_urgent};

pub(crate) fn rule_subtitle(rule: &AlertRuleItem, a: &Alerts) -> String {
    let kind_lbl = match rule.trigger.get("kind").and_then(|v| v.as_str()) {
        Some("multi_camera") => a.kind_multi_camera,
        Some("inactivity") => a.kind_inactivity,
        Some("health") => a.kind_health,
        _ => a.kind_movement,
    };
    let sched = if rule.only_when_away {
        a.schedule_away_only.to_string()
    } else {
        rule.schedule.as_ref().map_or_else(
            || a.schedule_always.to_string(),
            |s| format!("{}–{}", fmt_hhmm(s.start_min), fmt_hhmm(s.end_min)),
        )
    };
    format!("{kind_lbl} · {sched}")
}

const fn copy(a: &Alerts, id: PresetId) -> (&'static str, &'static str) {
    match id {
        PresetId::NightWatch => (a.p_night_name, a.p_night_desc),
        PresetId::WhileAway => (a.p_away_name, a.p_away_desc),
        PresetId::MorningCheckin => (a.p_morning_name, a.p_morning_desc),
        PresetId::Tamper => (a.p_tamper_name, a.p_tamper_desc),
        PresetId::CameraHealth => (a.p_health_name, a.p_health_desc),
        PresetId::EntryPath => (a.p_path_name, a.p_path_desc),
    }
}

fn pick_state(
    id: PresetId,
    cameras: Signal<Vec<(String, String)>>,
    overview: RwSignal<AlertsOverview>,
) -> RuleFormState {
    let (name, _) = copy(&w().alerts, id);
    let ids: Vec<String> = cameras.with_untracked(|v| v.iter().map(|(c, _)| c.clone()).collect());
    let cloud_only = overview.with_untracked(|o| o.is_cloud_only);
    build_preset(id, name, &ids, cloud_only)
}

#[component]
pub(crate) fn PresetGrid(
    cameras: Signal<Vec<(String, String)>>,
    overview: RwSignal<AlertsOverview>,
    on_pick: Callback<RuleFormState>,
) -> impl IntoView {
    let a = &w().alerts;
    view! {
        <section class="alert-presets-box">
            <h3>{a.presets_title}</h3>
            <p class="hint">{a.presets_hint}</p>
            <div class="alert-presets">
                {move || available_presets(cameras.with(Vec::len)).into_iter().map(|id| {
                    let (name, desc) = copy(a, id);
                    let urgent = preset_urgent(id);
                    view! {
                        <button type="button" class="alert-preset-card"
                            on:click=move |_| on_pick.run(pick_state(id, cameras, overview))>
                            <div class="alert-card-head">
                                <strong>{name}</strong>
                                {urgent.then(|| view! { <span class="alert-pill urgent">{a.urgency_urgent}</span> })}
                            </div>
                            <p class="hint">{desc}</p>
                        </button>
                    }
                }).collect_view()}
            </div>
        </section>
    }
}

#[component]
pub(crate) fn PresetStrip(
    cameras: Signal<Vec<(String, String)>>,
    overview: RwSignal<AlertsOverview>,
    on_pick: Callback<RuleFormState>,
) -> impl IntoView {
    let a = &w().alerts;
    view! {
        <div class="alert-preset-strip">
            <span class="hint">{a.presets_title}":"</span>
            {move || available_presets(cameras.with(Vec::len)).into_iter().map(|id| {
                let (name, _) = copy(a, id);
                view! {
                    <button type="button" class="secondary"
                        on:click=move |_| on_pick.run(pick_state(id, cameras, overview))>
                        {name}
                    </button>
                }
            }).collect_view()}
        </div>
    }
}
