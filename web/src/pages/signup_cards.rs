//! Tactile choice cards and page shell for `/signup`.

use crate::locales::w;
use leptos::prelude::*;

pub(crate) fn signup_shell(inner: AnyView) -> AnyView {
    view! {
        <div class="login-page signup-page">
            <a class="mark" href="/"><img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam"</a>
            <div class="login-box">{inner}</div>
        </div>
    }
    .into_any()
}

/// Two-column Monthly vs Yearly billing cards with top radio header, aligned prices, and single-line badge.
#[component]
pub(crate) fn BillingCards(interval: RwSignal<&'static str>) -> impl IntoView {
    let b = &w().billing;
    view! {
        <fieldset class="choice-group">
            <legend class="choice-legend">{b.interval_label}</legend>
            <div class="choice-grid">
                <label class="choice-card billing-card" class:is-selected=move || interval.get() == "month">
                    <input class="sr" type="radio" name="iv" value="month" checked=move || interval.get() == "month" on:change=move |_| interval.set("month") />
                    <span class="choice-head">
                        <span class="choice-dot" aria-hidden="true"></span>
                        <span class="choice-title">{b.monthly_title}</span>
                    </span>
                    <span class="choice-price">{b.monthly_price}</span>
                    <span class="choice-sub">{b.monthly_other}</span>
                </label>
                <label class="choice-card billing-card" class:is-selected=move || interval.get() == "year">
                    <input class="sr" type="radio" name="iv" value="year" checked=move || interval.get() == "year" on:change=move |_| interval.set("year") />
                    <span class="choice-head">
                        <span class="choice-dot" aria-hidden="true"></span>
                        <span class="choice-title">{b.yearly_title}</span>
                    </span>
                    <span class="choice-price">{b.yearly_price}</span>
                    <span class="choice-sub">{b.yearly_other}</span>
                    <span class="choice-badge">{b.yearly_badge}</span>
                </label>
            </div>
        </fieldset>
    }
}

/// Stacked setup-mode choice cards ("Run my home for me" vs "Keep a copy of my home").
#[component]
pub(crate) fn ModeCards(mode: RwSignal<&'static str>) -> impl IntoView {
    let b = &w().billing;
    view! {
        <fieldset class="choice-group">
            <legend class="choice-legend">{b.mode_label}</legend>
            <p class="choice-hint">{b.mode_hint}</p>
            <div class="choice-stack">
                <label class="choice-card" class:is-selected=move || mode.get() == "cloud">
                    <input class="sr" type="radio" name="mode" value="cloud" checked=move || mode.get() == "cloud" on:change=move |_| mode.set("cloud") />
                    <span class="choice-dot" aria-hidden="true"></span>
                    <span class="choice-body"><span class="choice-title">{b.mode_cloud}</span><span class="choice-sub">{b.mode_cloud_hint}</span></span>
                </label>
                <label class="choice-card" class:is-selected=move || mode.get() == "linked">
                    <input class="sr" type="radio" name="mode" value="linked" checked=move || mode.get() == "linked" on:change=move |_| mode.set("linked") />
                    <span class="choice-dot" aria-hidden="true"></span>
                    <span class="choice-body"><span class="choice-title">{b.mode_linked}</span><span class="choice-sub">{b.mode_linked_hint}</span></span>
                </label>
            </div>
        </fieldset>
    }
}
