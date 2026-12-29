//! The camera view's parts: the stage and its lines, and the day beside it.

use crate::actions::wording::days::page_day_title;
use crate::actions::wording::videos::videos;
use crate::adapters::scroll::scroll_to;
use crate::components::day::chips::Chips;
use crate::components::day::hours::Hours;
use crate::components::day::strip::DayStrip;
use crate::components::day::videos::Videos;
use crate::components::header::Header;
use crate::components::icon;
use crate::locales::{fill, w};
use crate::models::day_list::{Load, Vid};
use crate::pages::camera_settings::layout::CameraSettingsPage;
use crate::pages::camera_view::film_line::own_film;
use crate::pages::camera_view::lines::{line_one, line_two};
use crate::pages::camera_view::nav::Nav;
use crate::pages::camera_view::stage::stage;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;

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
        scroll_to(0.0);
    });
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
                        {day_head(v, listed)}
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

/// The day's heading over its videos: the day, and how many videos it has.
fn day_head(v: V, listed: Signal<Option<String>>) -> impl IntoView {
    move || {
        let n = v.d.all.with(|a| {
            a.iter()
                .filter(|x| listed.with(|c| c.as_ref().is_none_or(|c| *c == x.p.camera)))
                .count()
        });
        let day = move || page_day_title(v.d.day.get(), &v.tz(), v.ctx.now.get());
        view! { <div class="sec-head"><h2>{day}</h2><span class="hint">{(v.d.state.get() == Load::Ready && n > 0).then(|| videos(n, false))}</span></div> }
    }
}
