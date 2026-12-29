//! The day's film on its summary: playing, or its picture with a play button.

use crate::actions::recap::recap_words::film_seconds;
use crate::components::icon;
use crate::components::recap::day_film::DayFilm;
use crate::components::recap::pictures::Collage;
use crate::locales::w;
use crate::pages::recap::summary::SummedUp;
use leptos::prelude::*;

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
}
