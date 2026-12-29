//! What the server made of a finished day: the film, a few moments, and who was off.

use crate::actions::layer::Layer;
use crate::actions::recap::recaps::Recaps;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::times::hm;
use crate::components::recap::pictures::MomentPic;
use crate::locales::w;
use crate::models::want::Want;
use domain::{DayRecap, DayVideo};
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
    /// A few moments of the day, each a picture that opens its video.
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
}
