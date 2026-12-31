//! What to do on the old phone, at home.

use crate::actions::adding::look_out::{look_out, this_device};
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::page;
use crate::components::add_camera::cloud_steps::CloudSteps;
use crate::components::icon;
use crate::components::join_request::JoinRequest;
use crate::components::setup_paths::{PathKind, SetupPaths, home_lan_url};
use crate::locales::{rich, w};
use leptos::prelude::*;

/// What to do on the old phone, and what's quiet beside it. `wifi`: a ready-made camera, at home.
#[component]
pub(crate) fn Steps(home: HomeCtx, wifi: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let at_home = ctx.lan.get_untracked();
    if !at_home && !ctx.account.with_untracked(|a| a.limits.cloud_enabled) {
        return view! {
            <SetupPaths kind=PathKind::AddCamera read_only=ctx.is_read_only() lan_url=home_lan_url(home) />
        }
        .into_any();
    }
    look_out(ctx);
    let here = this_device(ctx, &home.info.with_untracked(|s| s.id.clone()));
    // "open https://… on a laptop": of the address, only what has to be typed
    let laptop = move || {
        here.get().filter(|_| at_home).map(|h| {
            h.split("/camera")
                .next()
                .filter(|o| !o.is_empty())
                .map_or_else(|| page::window().location().origin().unwrap_or_default(), String::from)
        })
    };
    view! {
        {if at_home { view! { <HomeSteps home=home /> }.into_any() } else { view! { <CloudSteps home=home /> }.into_any() }}
        {move || laptop().map(|a| view! {
            <p class="also">{rich(w().pair.laptop, |key| (key == "address").then(|| view! { <b class="address" translate="no">{a.clone()}</b> }.into_any()))}</p>
        })}
        <div class="actions else">
            {at_home.then(|| view! { <button type="button" class="quiet" on:click=move |_| wifi.run(())>{w().pair.add_a_wi_fi_camera}</button> })}
            // a full load: the camera page reads its home from the address
            {move || here.get().map(|h| view! { <a class="button quiet" rel="external" href=h>{w().pair.use_this_device_instead}</a> })}
        </div>
    }
    .into_any()
}

#[component]
pub(crate) fn HomeSteps(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let name = move || home.info.with(|s| s.name.clone());
    let address = move || {
        home.health.with(|h| {
            h.as_ref().and_then(|h| {
                h.lan
                    .iter()
                    .find_map(|u| u.strip_prefix("http://").map(|a| a.trim_end_matches('/').to_string()))
            })
        })
    };
    let waiting = Memo::new(move |_| {
        home.info.with(|s| {
            s.cameras
                .iter()
                .filter(|c| c.pending)
                .map(|c| c.id.clone())
                .collect::<Vec<_>>()
        })
    });
    let first = Memo::new(move |_| waiting.with(|w| w.first().cloned()));
    let more = Memo::new(move |_| waiting.with(Vec::len).saturating_sub(1));
    view! {
        <ol class="steps">
            <li>{w().pair.install_on_wifi_step}</li>
            <li>
                {move || {
                    let addr = address();
                    let template = if addr.is_some() { w().pair.found_address } else { w().pair.found_home };
                    rich(template, |key| match key {
                        "home" => Some(view! { <span translate="no">{name}</span> }.into_any()),
                        "address" => addr.as_ref().map(|a| view! { <b class="address" translate="no">{a.clone()}</b> }.into_any()),
                        _ => None,
                    })
                }}
            </li>
            <li>{w().pair.name_step}</li>
        </ol>
        {move || match first.get().filter(|_| ctx.owner.get()) {
            Some(id) => view! { <JoinRequest home=home id=id more=more /> }.into_any(),
            None => view! { <p class="waits" role="status">{icon::unknown()}{w().pair.waiting_for_it}</p> }.into_any(),
        }}
    }
}
