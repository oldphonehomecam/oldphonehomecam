//! Logged-out invite gate: Invite Context Card, Google shortcut, and New account / Log in tabs.

use crate::actions::login::fields::LoginFields;
use crate::actions::login::replaced_password::NewPassword;
use crate::adapters::page::focus_soon;
use crate::adapters::passkey::options::can_use_passkeys;
use crate::adapters::storage;
use crate::components::login::auth_alts::google_enabled;
use crate::components::login::auth_shell::auth_shell;
use crate::components::login::choose_password::ChoosePassword;
use crate::components::login::email_panel::{EmailPanel, EmailPanelKind};
use crate::locales::w;
use crate::pages::invite_login::invite_login_tab;
use leptos::prelude::*;

#[derive(Clone, PartialEq, Eq)]
enum GateMode {
    Signup,
    Login,
    Forgot,
    Temporary { email: String, current: String },
}

#[component]
pub(crate) fn InviteGate(notice: RwSignal<Option<&'static str>>, on_done: Callback<()>) -> impl IntoView {
    let (email, mode, google, passkey) = (
        RwSignal::new(String::new()),
        RwSignal::new(GateMode::Signup),
        google_enabled(),
        can_use_passkeys(),
    );
    let f = LoginFields::with_email(None, email);
    let to_login = Callback::new(move |()| {
        mode.set(GateMode::Login);
        focus_soon("#owner-email");
    });
    let to_login_pw = Callback::new(move |()| {
        mode.set(GateMode::Login);
        focus_soon(if email.with_untracked(|e| e.trim().is_empty()) {
            "#owner-email"
        } else {
            "#owner-pw"
        });
    });
    let got_temp = Callback::new(move |(email, current)| mode.set(GateMode::Temporary { email, current }));
    let on_forgot = Callback::new(move |()| mode.set(GateMode::Forgot));
    let tab_keys = move |e: leptos::ev::KeyboardEvent| {
        if matches!(e.key().as_str(), "ArrowLeft" | "ArrowRight") {
            e.prevent_default();
            mode.update(|m| {
                *m = if *m == GateMode::Signup {
                    GateMode::Login
                } else {
                    GateMode::Signup
                }
            });
        }
    };
    let inv = &w().invite;
    let tab_vis = move || matches!(mode.get(), GateMode::Login | GateMode::Signup) && !f.code_step.get();
    auth_shell(view! {
        <div class="invite-card"><h1 id="page-title" tabindex="-1">{inv.card_title}</h1><p>{inv.card_body}</p></div>
        {move || notice.get().map(|m| view! { <div class="auth-notice"><p>{m}</p></div> })}
        <Show when=move || tab_vis() && google.get()>
            <a class="button secondary auth-full invite-google" rel="external" href="/api/auth/google/start" on:click=move |_| storage::tab_set("hc_invite_return", "1")>{w().auth.google_login}</a>
            <p class="hint invite-google-note">{inv.google_helper}</p>
            <div class="auth-or invite-or" aria-hidden="true"><span>{inv.or_email}</span></div>
        </Show>
        <Show when=tab_vis>
            <div class="invite-tabs" role="tablist" on:keydown=tab_keys>
                <button type="button" role="tab" aria-selected=move || (mode.get() == GateMode::Signup).to_string() on:click=move |_| { mode.set(GateMode::Signup); focus_soon("#recovery-email"); }>{inv.tab_signup}</button>
                <button type="button" role="tab" aria-selected=move || (mode.get() == GateMode::Login).to_string() on:click=move |_| { mode.set(GateMode::Login); focus_soon("#owner-email"); }>{inv.tab_login}</button>
            </div>
        </Show>
        {move || match mode.get() {
            GateMode::Signup => view! { <EmailPanel kind=EmailPanelKind::Signup email=email page=false hide_heading=true email_hint=inv.signup_email_hint on_done=to_login_pw /> }.into_any(),
            GateMode::Login => invite_login_tab(f, passkey, on_done, got_temp, on_forgot),
            GateMode::Forgot => view! { <EmailPanel kind=EmailPanelKind::Forgot email=email page=false on_back=to_login on_done=to_login_pw /> }.into_any(),
            GateMode::Temporary { email, current } => view! { <ChoosePassword kind=NewPassword::Temporary { email, current } page=false on_done=on_done on_logged_out=to_login /> }.into_any(),
        }}
    }.into_any())
}
