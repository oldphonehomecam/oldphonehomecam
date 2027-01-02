//! Top-level `/alerts` page: connects account, loads overview + 30-day history, hosts History & Rules tabs.

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::NavigateOptions;
use leptos_router::hooks::use_navigate;

use crate::actions::alerts_api;
use crate::actions::connection::read_account::read_account;
use crate::actions::connection::watching::Watching;
use crate::adapters::{address, clock};
use crate::components::header::Header;
use crate::components::login::whole_page::LoginPage;
use crate::locales::w;
use crate::models::alerts::{AlertEventItem, AlertsOverview};
use crate::pages::alerts::history::HistoryTab;
use crate::pages::alerts::mode_bar::ModeBar;
use crate::pages::alerts::rules::RulesTab;

#[component]
pub fn AlertsPage() -> impl IntoView {
    let watching = expect_context::<Watching>();
    let Watching { ctx, conn, .. } = watching;
    provide_context(ctx);
    watching.enter();
    read_account(conn);
    on_cleanup(move || watching.leave());

    let param_home = StoredValue::new(address::param("home_id"));
    let home_id = Signal::derive(move || {
        param_home
            .get_value()
            .or_else(|| ctx.homes.with(|v| v.first().map(|h| h.id.clone())))
            .unwrap_or_default()
    });
    let home_info = Memo::new(move |_| ctx.homes.with(|v| v.iter().find(|h| h.id == home_id.get()).cloned()));
    let tz = Signal::derive(move || home_info.with(|h| h.as_ref().map_or_else(|| "UTC".into(), |h| h.tz.clone())));
    let cameras = Signal::derive(move || home_info.with(|h| alerts_api::home_cameras(h.as_ref())));

    let (tab, loaded) = (RwSignal::new("history"), RwSignal::new(false));
    let overview = RwSignal::new(AlertsOverview::default());
    let events = RwSignal::new(Vec::<AlertEventItem>::new());
    let (has_more, err) = (RwSignal::new(false), RwSignal::new(Option::<String>::None));
    let reload = Callback::new(move |()| {
        let hid = home_id.get_untracked();
        if hid.is_empty() {
            return;
        }
        err.set(None);
        spawn_local(async move {
            match alerts_api::load_overview(&hid).await {
                Ok(ov) => {
                    overview.set(ov);
                    loaded.set(true);
                }
                Err(_) => err.set(Some(w().alerts.load_failed.into())),
            }
            if let Ok(list) = alerts_api::load_events(&hid, None).await {
                has_more.set(list.len() >= 30);
                events.set(list);
            }
        });
    });
    Effect::new(move |_| {
        if !conn.need_login.get() && !home_id.get().is_empty() {
            reload.run(());
        }
    });

    let nav = StoredValue::new(use_navigate());
    let back = (
        Signal::stored(w().shared.your_cameras.to_string()),
        Callback::new(move |()| nav.with_value(|n| n("/watch", NavigateOptions::default()))),
    );
    let logged_in = Callback::new(move |()| {
        conn.why.set(None);
        conn.free_gate.set(false);
        conn.start();
    });
    let a = &w().alerts;
    let now_secs = (clock::now_ms().max(0) / 1000) as u64;
    view! {
        <Show when=move || conn.need_login.get()><LoginPage why=conn.why.into() on_done=logged_in /></Show>
        <Show when=move || !conn.need_login.get()>
            <div class="alerts-page">
                <Header back=back title=a.title id="page-title" />
                {move || err.get().map(|e| view! { <p class="field-error" role="alert">{e}</p> })}
                <Show when=move || loaded.get() && overview.with(|o| o.read_only)><p class="alert-caveat">{a.read_only_note}</p></Show>
                <Show when=move || loaded.get()>
                    <ModeBar home_id=home_id overview=overview now_secs=now_secs err=err reload=reload />
                    <div class="alerts-tabs" role="tablist">
                        <button type="button" role="tab" class:on=move || tab.get() == "history" on:click=move |_| tab.set("history")>{a.tab_history}</button>
                        <button type="button" role="tab" class:on=move || tab.get() == "rules" on:click=move |_| tab.set("rules")>{a.tab_rules}</button>
                    </div>
                    <Show when=move || tab.get() == "history">
                        <HistoryTab home_id=home_id tz=tz is_owner=Signal::derive(move || overview.with(|o| o.is_owner)) events=events has_more=has_more err=err />
                    </Show>
                    <Show when=move || tab.get() == "rules">
                        <RulesTab home_id=home_id overview=overview cameras=cameras err=err reload=reload />
                    </Show>
                </Show>
            </div>
        </Show>
    }
}
