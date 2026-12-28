//! A home's cameras as they are now, and those put away.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_videos::DayVideos;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::components::icon;
use crate::components::tile::Tile;
use crate::locales::{fill, w};
use crate::pages::recap::recap_line::RecapLine;
use crate::pages::watch::home_clock::clock_there;
use domain::HomeInfo;
use leptos::prelude::*;

/// A home's cameras on its first page: those in use, and those put away.
#[derive(Clone, Copy)]
pub(crate) struct CamerasNow {
    pub(crate) used: Memo<Vec<String>>,
    pub(crate) away: Memo<Vec<String>>,
    pub(crate) show_away: RwSignal<bool>,
    pub(crate) any: Memo<bool>,
}

impl CamerasNow {
    pub(crate) fn new(info: Memo<HomeInfo>) -> Self {
        // each in its place, by name: people find a camera by where it is
        let order = Memo::new(move |_| {
            info.with(|s| {
                let mut v: Vec<_> = s
                    .cameras
                    .iter()
                    .filter(|c| !c.pending)
                    .map(|c| (c.name.to_lowercase(), c.id.clone(), c.settings.retired))
                    .collect();
                v.sort();
                v
            })
        });
        let used =
            Memo::new(move |_| order.with(|v| v.iter().filter(|c| !c.2).map(|c| c.1.clone()).collect::<Vec<_>>()));
        let away =
            Memo::new(move |_| order.with(|v| v.iter().filter(|c| c.2).map(|c| c.1.clone()).collect::<Vec<_>>()));
        let show_away = RwSignal::new(false);
        let any = Memo::new(move |_| order.with(|v| !v.is_empty()));
        Self {
            used,
            away,
            show_away,
            any,
        }
    }
}

/// What the cameras' part of a home needs.
#[derive(Clone, Copy)]
pub(crate) struct NowPart {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    pub(crate) today: DayVideos,
    pub(crate) several: Memo<bool>,
    pub(crate) cameras: CamerasNow,
    pub(crate) open_camera: Callback<String>,
    pub(crate) on_add_camera: Callback<(String, String, String)>,
    pub(crate) add_btn_id: StoredValue<String>,
}

/// The home's cameras as they are now, "Add a camera", those put away, and the day's recap.
pub(crate) fn now_part(p: NowPart) -> impl IntoView {
    let NowPart {
        ctx,
        home,
        today,
        several,
        cameras,
        open_camera,
        on_add_camera,
        add_btn_id,
    } = p;
    let CamerasNow {
        used, away, show_away, ..
    } = cameras;
    let add = move || {
        let (sid, sname) = home.info.with_untracked(|s| (s.id.clone(), s.name.clone()));
        on_add_camera.run((sid, sname, format!("#{}", add_btn_id.get_value())));
    };
    let can_add = move || ctx.owner.get() && !ctx.is_read_only();
    view! {
        <div class="now">
            <div class="sec-head"><h2>{w().watch.now}</h2><Show when=move || several.get() fallback=move || view! { <span class="hint">{move || clock_there(ctx, home)}</span> }>""</Show></div>
            <div class="tiles" data-n=move || used.with(Vec::len).to_string()>
                <For each=move || used.get() key=Clone::clone let:id>
                    <Tile home=home id=id today=today open=open_camera />
                </For>
                <Show when=move || can_add()>
                    <button type="button" id=add_btn_id.get_value() class="bare tile add" on:click=move |_| add()>{icon::plus()}<span>{w().shared.add_camera}</span></button>
                </Show>
            </div>
            <Show when=move || !away.with(Vec::is_empty)>
                <button type="button" class="quiet" aria-expanded=move || show_away.get().to_string() on:click=move |_| show_away.update(|s| *s = !*s)>
                    {move || put_away_words(away.with(Vec::len), show_away.get())}
                </button>
                <Show when=move || show_away.get()>
                    <div class="tiles"><For each=move || away.get() key=Clone::clone let:id><Tile home=home id=id today=today open=open_camera /></For></div>
                </Show>
            </Show>
            <RecapLine home=home />
        </div>
    }
}

/// "2 cameras put away ▾"
pub(crate) fn put_away_words(n: usize, shown: bool) -> String {
    let one = crate::locales::lang().one(n as i64);
    let count = fill(
        if one {
            w().watch.camera_one
        } else {
            w().watch.camera_other
        },
        &[("n", &n)],
    );
    let template = if one {
        w().watch.put_away_one
    } else {
        w().watch.put_away_other
    };
    fill(
        template,
        &[("count", &count), ("arrow", &(if shown { "▴" } else { "▾" }))],
    )
}
