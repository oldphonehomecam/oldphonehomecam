//! What the server made of a finished day: the film, a few moments, and who was off.

use crate::actions::layer::Layer;
use crate::actions::recap::read_recap::known_gaps;
use crate::actions::recap::recap_words::{film_seconds, off_ms, was_off};
use crate::actions::recap::recaps::Recaps;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::lengths::length;
use crate::actions::wording::lists::and;
use crate::actions::wording::times::hm;
use crate::components::icon;
use crate::components::recap::day_film::DayFilm;
use crate::components::recap::pictures::{Collage, MomentPic};
use crate::locales::{fill, w};
use crate::models::want::Want;
use domain::{CameraRecap, DayRecap, DayVideo};
use leptos::prelude::*;

/// What our server made of a finished day: the film, a few moments, and who was off.
#[component]
pub(crate) fn Summary(
    home: HomeCtx,
    r: DayRecap,
    only: Signal<Option<String>>,
    film: Layer,
    open: Callback<Want>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let recaps = expect_context::<Recaps>();
    let tz = StoredValue::new(home.info.with_untracked(|s| s.tz.clone()));
    let name = StoredValue::new(home.info.with_untracked(|s| s.name.clone()));
    if recaps.play.get_value() && r.video.is_some() {
        film.open();
    }
    let all = move || only.with(Option::is_none);
    let r = StoredValue::new(r);
    let video = StoredValue::new(
        r.with_value(|r| r.video.clone())
            .filter(|_| !ctx.quota_hit.get_untracked()),
    );
    let s = SummedUp {
        recaps,
        home,
        name,
        tz,
        r,
        video,
        only,
        film,
        open,
    };
    let times = RwSignal::new(false);
    view! {
        <Show when=all>{move || s.card()}{move || s.moments()}</Show>
        {move || s.off(times)}
    }
}

/// What the parts of a day's summary share.
#[derive(Clone, Copy)]
pub(crate) struct SummedUp {
    pub(crate) recaps: Recaps,
    pub(crate) home: HomeCtx,
    pub(crate) name: StoredValue<String>,
    pub(crate) tz: StoredValue<String>,
    pub(crate) r: StoredValue<DayRecap>,
    /// the day's film; none when it can't play now
    pub(crate) video: StoredValue<Option<DayVideo>>,
    pub(crate) only: Signal<Option<String>>,
    pub(crate) film: Layer,
    pub(crate) open: Callback<Want>,
}

impl SummedUp {
    /// The film, or its picture with a play button.
    pub(crate) fn card(self) -> Option<AnyView> {
        let Self {
            recaps,
            name,
            tz,
            r,
            film,
            ..
        } = self;
        let v = self.video.get_value()?;
        let poster = r.with_value(|r| r.video.as_ref().and_then(|v| v.picture.clone()));
        let (tz, name) = (tz.get_value(), name.get_value());
        Some(if film.is_open() {
            view! { <DayFilm v=v home=name r=r.get_value() tz=tz close=Callback::new(move |()| film.close()) /> }
                .into_any()
        } else {
            view! {
                <button type="button" class="bare film" on:click=move |_| { recaps.play.set_value(true); film.open(); }>
                    <span class="pic">{poster.map(|h| view! { <Collage hash=h /> })}<span class="go">{icon::play()}</span></span>
                    <span class="t">{film_seconds(v.secs, w().recap.day_seconds_one, w().recap.day_seconds_other)}</span>
                </button>
            }
            .into_any()
        })
    }

    pub(crate) fn moments(self) -> Option<impl IntoView> {
        let Self { tz, r, open, .. } = self;
        r.with_value(|r| {
            let pics = r.moments.iter().map(|m| {
                let who = r.cameras.iter().find(|c| c.camera == m.camera).map_or_default(|c| c.name.clone());
                let time = tz.with_value(|tz| hm(m.start, tz));
                view! { <MomentPic m=m.clone() name=who time=time open=open day=r.day.clone() /> }
            });
            (!r.moments.is_empty()).then(|| view! { <div class="moments" role="group" aria-label=w().recap.from_the_day>{pics.collect_view()}</div> })
        })
    }

    /// Who was off: for all in one line, the `times` behind it; for one camera its times.
    pub(crate) fn off(self, times: RwSignal<bool>) -> Option<AnyView> {
        let Self { home, tz, only, .. } = self;
        self.r.with_value(|r| {
            let of: Vec<CameraRecap> = known_gaps(home, r).into_iter().filter(|c| !c.gaps.is_empty() && only.with(|o| o.as_ref().is_none_or(|o| *o == c.camera))).cloned().collect();
            let lines: Vec<String> = tz.with_value(|tz| of.iter().map(|c| was_off(c, r, tz)).collect());
            match of.as_slice() {
                [] => None,
                [one] if one.gaps.len() < 3 => Some(view! { <p class="listnote">{lines[0].clone()}</p> }.into_any()),
                _ => {
                    let total = |c: &CameraRecap| fill(w().recap.camera_off_time, &[("name", &c.name), ("duration", &(length((off_ms(c) / 60_000).max(1) * 60, false)))]);
                    let words = fill(w().recap.off_for_a_while, &[("value", &and(&of.iter().map(total).collect::<Vec<_>>()))]);
                    Some(view! {
                        <p class="listnote">{words}" "<button type="button" class="quiet" aria-expanded=move || times.get().to_string() on:click=move |_| times.update(|t| *t = !*t)>{move || if times.get() { w().recap.when_open } else { w().recap.when_closed }}</button></p>
                        <Show when=move || times.get()>{lines.iter().map(|l| view! { <p class="listnote">{l.clone()}</p> }).collect_view()}</Show>
                    }.into_any())
                }
            }
        })
    }
}
