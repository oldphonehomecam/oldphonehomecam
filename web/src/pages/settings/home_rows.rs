//! A home's name, time zone and end.

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::homes::why_fixed::home_off;
use crate::actions::settings::home_change::{home_row_title, home_url, patch_home};
use crate::actions::settings::op::Op;
use crate::actions::wording::zones::zone_line;
use crate::adapters::http;
use crate::adapters::page::focus_soon;
use crate::components::ask::Ask;
use crate::components::fold::Fold;
use crate::components::zones::Zones;
use crate::locales::{fill, w};
use leptos::prelude::*;

#[component]
pub(crate) fn ZoneRow(home: HomeCtx, several: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, op) = (RwSignal::new(false), Op::new());
    let tz = RwSignal::new(home.info.with_untracked(|s| s.tz.clone()));
    Effect::new(move |_| tz.set(home.info.with(|s| s.tz.clone())));
    Effect::new(move |was: Option<String>| {
        let now = tz.get();
        if was.as_ref().is_some_and(|w| *w != now) && home.info.with_untracked(|s| s.tz != now) {
            patch_home(
                ctx,
                home,
                op,
                &home.info.with_untracked(|s| s.name.clone()),
                &now,
                w().settings_page.time_zone_saved,
            );
        }
        now
    });
    let line = Signal::derive(move || zone_line(&home.info.with(|s| s.tz.clone())));
    let why = Memo::new(move |_| home_off(ctx, home));
    view! {
        <li>
            <Fold title=Signal::stored(home_row_title(home, several, w().settings_page.timezone, w().settings_page.timezone_home)) line=line open=open>
                <fieldset disabled=move || why.with(Option::is_some) || op.busy.get()>
                    <Zones id=home.info.with_untracked(|s| format!("home-tz-{}", s.id)) value=tz />
                </fieldset>
                <p class="hint">{w().settings_page.video_times_and_the_daily}</p>
                {op.error()}
            </Fold>
        </li>
    }
}

#[component]
pub(crate) fn NameRow(home: HomeCtx, several: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, op) = (RwSignal::new(false), Op::new());
    let typed = RwSignal::new(None::<String>);
    let field = StoredValue::new(home.info.with_untracked(|s| format!("home-name-{}", s.id)));
    let save = move || {
        // empty: the old one returns
        let Some(n) = typed
            .try_update(Option::take)
            .flatten()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
        else {
            return;
        };
        if home.info.with_untracked(|s| s.name != n) {
            patch_home(
                ctx,
                home,
                op,
                &n,
                &home.info.with_untracked(|s| s.tz.clone()),
                w().settings_page.name_saved,
            );
        }
    };
    let line = Signal::derive(move || home.info.with(|s| s.name.clone()));
    let title = if several {
        w().settings_page.this_homes_name
    } else {
        w().settings_page.the_homes_name
    };
    view! {
        <li>
            <Fold title=Signal::stored(title.to_string()) line=line open=open>
                <div class="field">
                    <label for=field.get_value()>{w().settings_page.name}</label>
                    <input id=field.get_value() type="text" maxlength="64" enterkeyhint="done" autocomplete="off" disabled=op.busy
                        prop:value=move || typed.get().unwrap_or_else(|| home.info.with(|s| s.name.clone()))
                        on:input=move |e| typed.set(Some(event_target_value(&e))) on:blur=move |_| save()
                        on:keydown=move |e: leptos::ev::KeyboardEvent| if e.key() == "Enter" { e.prevent_default(); save(); } />
                </div>
                {op.error()}
            </Fold>
        </li>
    }
}

#[component]
pub(crate) fn DeleteRow(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, op) = (RwSignal::new(false), Op::new());
    let erase = Callback::new(move |()| {
        let url = home_url(home, "");
        op.run(
            w().settings.delete_failed,
            async move { http::fetch_method("DELETE", &url, None).await },
            move |_| {
                ctx.frame.say(w().settings_page.home_deleted, false);
                ctx.refresh();
                focus_soon("#page-title");
            },
        );
    });
    let name = move || home.info.with(|s| s.name.clone());
    view! {
        <li>
            <Fold title=Signal::derive(move || fill(w().settings_page.delete, &[("name", &name())])) line=Signal::stored(w().settings_page.with_its_cameras_and_all.to_string()) open=open>
                <Ask question=fill(w().settings_page.delete_home_confirm, &[("name", &home.info.with_untracked(|s| s.name.clone()))]) keep=w().shared.keep_it act=w().shared.delete acting=w().settings_page.deleting
                    busy=op.busy.into() error=op.err on_keep=Callback::new(move |()| open.set(false)) on_act=erase />
            </Fold>
        </li>
    }
}
