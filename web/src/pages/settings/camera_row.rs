//! A camera in the list.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::newest_picture::newest_still;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::exceptions::exception;
use crate::components::icon;
use crate::locales::w;
use crate::pages::settings::camera_screen::CameraScreen;
use domain::Camera;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// A camera: its picture and name, and only an exception in words. One waiting to join leads to the
/// home's page, where it is let in with its picture.
pub(crate) fn camera_row(home: HomeCtx, ctx: Ctx, c: &Camera, screen: CameraScreen) -> impl IntoView + use<> {
    let id = c.id.clone();
    let pic = view! { <span class="pic" aria-hidden="true"><Picture home=home camera=c.clone() /></span> };
    let name = view! { <span class="title" translate="no">{c.name.clone()}</span> };
    if c.pending {
        let href = format!("/watch?home_id={}", home.info.with_untracked(|s| s.id.clone()));
        return view! {
            <a class="srow camera" href=href>{pic}<span class="text">{name}<span class="sub todo">{icon::todo()}{w().settings_page.wants_to_join}</span></span><span class="chev">{icon::next()}</span></a>
        }
        .into_any();
    }
    let what = exception(ctx, home, c, true).map(|e| {
        let bad = !c.settings.retired;
        view! { <span class="sub" class:bad=bad>{bad.then(icon::offline)}{e}</span> }
    });
    view! {
        <button type="button" class="bare srow camera" data-camera=id.clone() on:click=move |_| screen.show(&id)>
            {pic}<span class="text">{name}{what}</span><span class="chev">{icon::next()}</span>
        </button>
    }
    .into_any()
}

/// A camera's newest picture: the one this page already has, or asked for once.
#[component]
pub(crate) fn Picture(home: HomeCtx, camera: Camera) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let id = camera.id.clone();
    let url = Memo::new(move |_| ctx.pics.latest.with(|m| m.get(&id).map(|p| p.0.clone())));
    if url.get_untracked().is_none()
        && !camera.pending
        && let Some(c) = ctx.client.get_untracked()
    {
        let home_id = home.info.with_untracked(|s| s.id.clone());
        spawn_local(async move {
            if let Ok(Some(still)) = newest_still(&c, home_id, &camera).await
                && let Some(u) = ctx.pics.url(&c, &still.hash).await
            {
                ctx.pics.replace_latest(&camera.id, &still.hash, &u, still.t0);
            }
        });
    }
    move || url.get().map(|u| view! { <img src=u alt="" /> })
}
