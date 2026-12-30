//! Family members and waiting invites for an owned paid home (`docs/SIGN-IN.md` step 4).

use crate::actions::settings::home_change::{home_row_title, home_url};
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::http;
use crate::components::fold::Fold;
use crate::locales::{fill, w};
use crate::pages::settings::family_data::{FamilyList, MAX_FAMILY, check_invite, summary_line};
use crate::pages::settings::family_list::{FamilyListBody, send_invite_req};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::answers::Plan;

#[component]
pub(crate) fn FamilyRow(home: HomeCtx, several: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, busy, loaded) = (RwSignal::new(false), RwSignal::new(false), RwSignal::new(false));
    let (load_err, confirming) = (RwSignal::new(false), RwSignal::new(None::<String>));
    let (data, email) = (RwSignal::new(FamilyList::default()), RwSignal::new(String::new()));
    let (msg, err) = (RwSignal::new(None::<String>), RwSignal::new(None::<String>));
    let show = move || {
        !ctx.lan.get()
            && home.row(ctx).is_some_and(|r| !r.family)
            && ctx.account.with(|a| matches!(a.plan, Some(Plan::Basic | Plan::Plus)))
    };
    let reload = Callback::new(move |()| {
        let url = home_url(home, "/family");
        load_err.set(false);
        spawn_local(async move {
            match http::read::<FamilyList>("GET", &url, None).await {
                Ok(list) => drop((data.try_set(list), loaded.try_set(true))),
                Err(_) => drop((load_err.try_set(true), loaded.try_set(true))),
            }
        });
    });
    Effect::new(move |_| {
        if show() {
            reload.run(());
        }
    });
    let send = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let (addr, own) = (
            email.get_untracked().trim().to_string(),
            ctx.account.with_untracked(|a| a.email.clone()),
        );
        if let Some(problem) = data.with_untracked(|l| check_invite(&addr, &own, l)) {
            return err.set(Some(problem));
        }
        busy.set(true);
        err.set(None);
        msg.set(None);
        send_invite_req(home, addr, email, busy, msg, err, reload);
    };
    let title = Signal::derive(move || home_row_title(home, several, w().auth.family, w().auth.family_home));
    let line = Signal::derive(move || data.with(summary_line));
    let input_id = StoredValue::new(format!("fam-email-{}", home.info.with_untracked(|s| s.id.clone())));
    let f = &w().family;
    view! {
        <Show when=show>
            <li>
                <Fold title=title line=line open=open>
                    <div class="family-head">
                        <label for=input_id.get_value()>{f.invite_label}</label>
                        <p class="hint">{f.invite_hint}</p>
                        {move || {
                            let n = data.with(|d| d.members.len() + d.invites.len());
                            (n > 0).then(|| view! {
                                <p class="hint">{if n >= MAX_FAMILY { fill(f.slot_full, &[("max", &MAX_FAMILY)]) } else { fill(f.slot_count, &[("count", &n), ("max", &MAX_FAMILY)]) }}</p>
                            })
                        }}
                    </div>
                    <form class="family-form" novalidate on:submit=send>
                        <input id=input_id.get_value() type="email" autocomplete="email" autocapitalize="none" spellcheck="false"
                            placeholder=f.email_placeholder readonly=busy aria-invalid=move || err.with(Option::is_some).to_string()
                            prop:value=email on:input=move |e| { email.set(event_target_value(&e)); err.set(None); } />
                        <button type="submit" disabled=move || busy.get() || data.with(|d| d.members.len() + d.invites.len() >= MAX_FAMILY) aria-busy=move || busy.get().to_string()>
                            {move || if busy.get() { w().auth.sending } else { w().auth.family_invite }}
                        </button>
                    </form>
                    <Show when=move || msg.with(Option::is_some)><p class="done" role="status">"✓ "{move || msg.get()}</p></Show>
                    <Show when=move || err.with(Option::is_some)><p class="field-error" role="alert">{move || err.get()}</p></Show>
                    <FamilyListBody home=home loaded=loaded load_err=load_err data=data confirming=confirming msg=msg reload=reload />
                </Fold>
            </li>
        </Show>
    }
}
