//! The link-by-code form (`/link`, B3).

use crate::actions::frame::Frame;
use crate::actions::login::link_submit::LinkState;
use crate::adapters::page::focus_soon;
use crate::locales::{rich, w};
use crate::services::code_format::format_link_code;
use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub(crate) fn LinkForm(code: RwSignal<String>, email: Signal<String>, on_linked: Callback<String>) -> impl IntoView {
    let frame = expect_context::<Frame>();
    let s = LinkState::new(code);
    if code.get_untracked().is_empty() {
        focus_soon("#link-code");
    }

    let on_keydown = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Backspace" {
            let cur = code.get_untracked();
            if cur.len() == 5 && cur.ends_with('-') {
                e.prevent_default();
                code.set(cur[..3].to_string());
                s.err.set(None);
                s.plan_web.set(false);
            }
        }
    };
    let on_input = move |e: leptos::ev::Event| {
        code.set(format_link_code(&event_target_value(&e)));
        s.err.set(None);
        s.plan_web.set(false);
    };
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        s.submit(frame, on_linked);
    };
    view! {
        <h1 class="auth-title">{w().link.title}</h1>
        <Show when=move || !email.with(String::is_empty)>
            <p class="trust-badge">{move || {
                let who = email.get();
                rich(w().link.linking_to, |k| (k == "email").then(|| view! { <strong class="email-val" title=who.clone()>{who.clone()}</strong> }.into_any()))
            }}</p>
        </Show>
        <p class="lead">{w().link.lead}</p>
        <form class="login-form link-form" novalidate on:submit=submit>
            <div class="field">
                <label for="link-code">{w().link.code_label}</label>
                <input id="link-code" class="link-code-input" type="text" autocomplete="off" autocapitalize="characters"
                    spellcheck="false" maxlength="9" placeholder=w().link.code_placeholder readonly=s.busy
                    aria-describedby="link-hint link-err" aria-invalid=move || s.err.with(Option::is_some).to_string()
                    prop:value=move || code.get() on:input=on_input on:keydown=on_keydown />
                <p class="hint" id="link-hint">{rich(w().link.code_hint, |k| (k == "cmd").then(|| view! { <code>"./install.sh link"</code> }.into_any()))}</p>
                <p class="field-error" id="link-err" role="alert">{move || s.err.get()}</p>
                <Show when=move || s.plan_web.get()>
                    <A href="/settings" attr:class="button quiet link-settings">{w().link.open_settings}</A>
                </Show>
            </div>
            <button type="submit" id="link-go" disabled=move || s.busy.get() || s.wait.get() != 0 aria-busy=move || s.busy.get().to_string()>
                {move || if s.busy.get() { w().link.linking } else { w().link.submit }}
            </button>
        </form>
        <div class="auth-foot-center"><A href="/watch" attr:class="button quiet auth-full-quiet">{w().link.back_to_cameras}</A></div>
    }
}
