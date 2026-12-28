//! A day of a home on its own page (`#recap=2026-12-19&home=<home>`): its videos as anywhere, and over them, on
//! a finished day of a home our server sums up, the day in a short film and a few moments. A home without one
//! shows nothing in its place (no teaser, no upsell).

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::layer::Layer;
use crate::actions::recap::recaps::Recaps;
use crate::adapters::page::focus_soon;
use crate::components::day::chips::Chips;
use crate::components::day::hours::Hours;
use crate::components::day::strip::DayStrip;
use crate::components::day::videos::Videos;
use crate::components::header::Header;
use crate::locales::w;
use crate::models::day_list::Vid;
use crate::models::want::Want;
use crate::pages::recap::shown_day::ShownDay;
use crate::pages::recap::summary::Summary;
use domain::Ms;
use leptos::prelude::*;

/// One home's day: the strip of days, what our server made of it, its cameras, hours and videos.
#[component]
pub(crate) fn DayPage(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let recaps = expect_context::<Recaps>();
    let p = ShownDay::new(ctx, recaps, home);
    let ShownDay {
        day, d, only, recap, ..
    } = p;
    let title = p.titled();
    focus_soon("#day-title");
    p.follow_recap();
    let home_name = Signal::derive(move || {
        if p.several() {
            home.info.with(|s| s.name.clone())
        } else {
            String::new()
        }
    });
    let back_to = Signal::derive(move || {
        if p.several() {
            w().recap.your_cameras.into()
        } else {
            home.info.with(|s| s.name.clone())
        }
    });
    let go_day = Callback::new(move |to: Ms| p.go(to));
    let pick = Callback::new(move |c: Option<String>| recaps.go(day.get_untracked(), c));
    let open = Callback::new(move |w: Want| {
        if let Some(f) = recaps.opens.get_value() {
            f.run((home, w));
        }
    });
    let open_vid = Callback::new(move |v: Vid| {
        open.run(Want::video(
            &v,
            (!d.is_today()).then(|| day.get_untracked()),
            only.with_untracked(Option::is_none),
        ));
    });
    let film = Layer::new().on_close(|| focus_soon(".film .pic"));
    let off_hours = Signal::derive(move || p.off_hours());
    view! {
        <section class="daypage" class:wide=move || recap.with(Option::is_none)>
            <Header back=(back_to, Callback::new(move |()| recaps.back())) title=title id="day-title" under=home_name>""</Header>
            <DayStrip d=d go=go_day />
            <div class="two">
                <div class="now">
                    {move || recap.get().filter(|r| !d.is_today() && r.day == day.get()).map(|r| view! { <Summary home=home r=r only=only film=film open=open /> })}
                </div>
                <div class="then">
                    <div class="daybox">
                        <Chips d=d camera=only pick=pick />
                        {move || p.head()}
                        <Hours d=d camera=only off_hours=off_hours />
                    </div>
                    <Videos d=d camera=only playing=Signal::stored(None) open=open_vid all=Callback::new(move |()| pick.run(None)) />
                </div>
            </div>
        </section>
    }
}
