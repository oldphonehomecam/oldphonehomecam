//! A camera, live or on a day: the stage and its lines, and the day beside it.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_times::day_ms;
use crate::actions::day::day_videos::DayVideos;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::days::page_day_title;
use crate::adapters::home_clock::midnight;
use crate::adapters::{clock, page};
use crate::components::day::chips::Chips;
use crate::components::day::hours::Hours;
use crate::components::day::strip::DayStrip;
use crate::components::day::videos::Videos;
use crate::components::header::Header;
use crate::components::icon;
use crate::locales::{fill, w};
use crate::models::day_list::{Load, Vid};
use crate::models::stage::Then;
use crate::models::want::Want;
use crate::pages::camera_settings::layout::CameraSettingsPage;
use crate::pages::camera_view::film_line::own_film;
use crate::pages::camera_view::follow::follow;
use crate::pages::camera_view::follow_page::follow_page;
use crate::pages::camera_view::lines::{line_one, line_two};
use crate::pages::camera_view::nav::Nav;
use crate::pages::camera_view::stage::stage;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;

#[component]
#[allow(clippy::needless_pass_by_value, reason = "Leptos props are owned")]
pub(crate) fn CameraView(home: HomeCtx, want: Want, nav: Nav) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let id = RwSignal::new(want.camera.clone());
    let camera = Memo::new(move |_| {
        home.info.with(|s| {
            s.cameras
                .iter()
                .find(|c| id.with(|id| c.id == *id) && !c.pending)
                .cloned()
        })
    });
    let name = Memo::new(move |prev: Option<&String>| {
        camera
            .with(|c| c.as_ref().map(|c| c.name.clone()))
            .or_else(|| prev.cloned())
            .unwrap_or_default()
    });
    let tz = home.info.with_untracked(|s| s.tz.clone());
    let today = midnight(clock::now_ms(), &tz);
    let start = want
        .day
        .as_deref()
        .and_then(|d| day_ms(d, &tz))
        .filter(|&d| d <= today)
        .unwrap_or(today);
    let v = V::new(ctx, home, id, camera, name, DayVideos::follow(ctx, home, start), nav.at);
    v.all.set(want.all);
    v.then.set_value(
        want.video
            .clone()
            .map(|id| Then::Video(id, want.play))
            .or_else(|| (start != today).then_some(Then::Newest)),
    );
    follow(v, nav, want.video.is_none() && start == today);
    follow_page(v, nav);
    view_of(v, nav)
}

/// The view's parts: the header, the stage with its two lines, the day; and the settings screen in
/// front when open.
pub(crate) fn view_of(v: V, nav: Nav) -> impl IntoView {
    let (ctx, home, camera, name) = (v.ctx, v.home, v.camera, v.name);
    let several = Signal::derive(move || {
        if ctx.homes.with(|s| s.len() > 1) {
            home.info.with(|s| s.name.clone())
        } else {
            String::new()
        }
    });
    let listed = Signal::derive(move || v.listed());
    let playing = Signal::derive(move || v.video_on().map(|p| (p.camera, p.id)));
    let open = Callback::new(move |x: Vid| {
        v.then.set_value(None);
        v.show_video(x, true);
        page::window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    let head = move || {
        let n = v.d.all.with(|a| {
            a.iter()
                .filter(|x| listed.with(|c| c.as_ref().is_none_or(|c| *c == x.p.camera)))
                .count()
        });
        let day = move || page_day_title(v.d.day.get(), &v.tz(), ctx.now.get());
        view! { <div class="sec-head"><h2>{day}</h2><span class="hint">{(v.d.state.get() == Load::Ready && n > 0).then(|| crate::actions::wording::videos::videos(n, false))}</span></div> }
    };
    view! {
        <section class="camera-view" style:display=move || if nav.settings.get() { "none" } else { "" }>
            <Header back=(nav.label, nav.back) title=name id="camera-title" under=several>
                <Show when=move || ctx.owner.get() && camera.with(Option::is_some)>
                    <button class="bare gear" id="cv-settings" aria-label=move || fill(w().view.camera_settings, &[("name", &name.get())]) title=w().settings.title on:click=move |_| nav.open_settings.run(())>{icon::settings()}</button>
                </Show>
            </Header>
            <div class="two">
                <div class="now">
                    <div class="stagebox">
                        {stage(v)}
                        {line_one(v)}
                    </div>
                    {line_two(v)}
                    {own_film(v)}
                </div>
                <div class="then">
                    <div class="daybox">
                        <DayStrip d=v.d go=Callback::new(move |to| v.set_day(to)) />
                        <Chips d=v.d camera=listed pick=Callback::new(move |c| v.choose(c)) />
                        {head}
                        <Hours d=v.d camera=listed />
                    </div>
                    <Videos d=v.d camera=listed playing=playing open=open all=Callback::new(move |()| v.choose(None)) />
                </div>
            </div>
        </section>
        <Show when=move || nav.settings.get() && ctx.owner.get()>
            <CameraSettingsPage home=home camera=camera name=name back=nav.close_settings gone=nav.gone />
        </Show>
    }
}
