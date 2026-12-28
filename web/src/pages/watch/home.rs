//! One home of the first page.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::checks::open_checks::Checks;
use crate::actions::recap::recaps::Recaps;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::home_clock::stamp;
use crate::components::add_camera::first_camera::FirstCamera;
use crate::components::checks::sentence::Sentence;
use crate::components::checks::sheet::ChecksSheet;
use crate::components::computers::asks::ComputerAsks;
use crate::components::join_request::JoinRequests;
use crate::components::place::questions::PlaceQuestions;
use crate::locales::w;
use crate::models::day_list::Vid;
use crate::models::want::Want;
use crate::pages::watch::cameras_now::{CamerasNow, NowPart, now_part};
use crate::pages::watch::home_clock::{clock_there, follow_today};
use crate::pages::watch::today_list::TodayList;
use domain::{HomeInfo, Ms};
use leptos::prelude::*;

/// With several homes: each one's sentence, at the top of the page.
#[derive(Clone, Copy)]
pub(crate) struct Lines(pub(crate) RwSignal<Vec<(String, Checks)>>);

/// One home: how it is, what asks to join, its cameras now, and what moved today.
#[component]
pub(crate) fn Home(
    info: HomeInfo,
    several: Memo<bool>,
    open: Callback<(HomeCtx, Want)>,
    wanted: RwSignal<Option<Want>>,
    show: Callback<(HomeCtx, Want)>,
    on_add_camera: Callback<(String, String, String)>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let recaps = expect_context::<Recaps>();
    let id = info.id;
    let add_btn_id = StoredValue::new(format!("add-camera-{id}"));
    let home = HomeCtx::follow(ctx, id.clone());
    let info = home.info;
    // a camera of this home the address asked for opens
    Effect::new(move |_| {
        let Some(w) = wanted.get() else { return };
        if info.with(|s| s.cameras.iter().any(|c| c.id == w.camera && !c.pending)) {
            wanted.set(None);
            show.run((home, w));
        }
    });
    let cameras = CamerasNow::new(info);
    let has_cameras = Memo::new(move |_| info.with(|s| !s.cameras.is_empty()));

    let today = follow_today(ctx, home);
    let checks = Checks::new(ctx, home);
    let lines = expect_context::<Lines>().0;
    lines.update(|l| l.push((id.clone(), checks)));
    on_cleanup(move || {
        lines.try_update(|l| l.retain(|x| x.0 != id));
    });
    let open_camera = Callback::new(move |id: String| {
        open.run((
            home,
            Want {
                camera: id,
                ..Want::default()
            },
        ));
    });
    let open_vid = Callback::new(move |v: Vid| open.run((home, Want::video(&v, None, true))));
    let open_day = Callback::new(move |day: Ms| {
        recaps.show(
            home,
            stamp(day, &home.info.with_untracked(|s| s.tz.clone()), false),
            false,
        );
    });
    let title = StoredValue::new(add_btn_id.with_value(|b| b.replace("add-camera", "home")));
    let now = NowPart {
        ctx,
        home,
        today,
        several,
        cameras,
        open_camera,
        on_add_camera,
        add_btn_id,
    };

    view! {
        <section class="home" data-home=move || info.with(|s| s.id.clone()) aria-labelledby=title.get_value()>
            {move || several.get().then(|| view! {
                <div class="home-head"><h2 id=title.get_value() translate="no">{move || info.with(|s| s.name.clone())}</h2><span class="hint">{move || clock_there(ctx, home)}</span></div>
            })}
            <Show when=move || !several.get()><Sentence n=checks named=Signal::stored(false) last=(today, open_vid) /></Show>
            <ChecksSheet n=checks open_camera=open_camera />
            <JoinRequests home=home />
            <ComputerAsks home=home />
            <PlaceQuestions home=home />
            <Show when=move || cameras.any.get()>
                <div class="two">
                    {now_part(now)}
                    <div class="then">
                        <TodayList home=home today=today several=several open=open_vid open_day=open_day />
                    </div>
                </div>
            </Show>
            <Show when=move || !has_cameras.get()>
                <FirstCamera home=home id=add_btn_id.get_value() />
            </Show>
            // the files themselves are on the home computer: its own page only
            <Show when=move || ctx.lan.get() && cameras.any.get()>
                <p class="files-link hint"><a href="/files/" target="_blank">{w().watch.the_videos_as_files_on}</a></p>
            </Show>
        </section>
    }
}
