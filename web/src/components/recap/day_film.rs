//! The day as one short video.

use crate::actions::recap::film_file::{FilmFile, FilmStep};
use crate::actions::recap::recap_words::film_seconds;
use crate::actions::recap::recaps::Recaps;
use crate::adapters::share_sheet;
use crate::components::icon;
use crate::components::playbar::controls::PlayBar;
use crate::components::recap::pictures::Collage;
use crate::locales::w;
use domain::{DayRecap, DayVideo};
use leptos::prelude::*;

/// The day as one short video: play it, share it, save it. It's fetched when first needed.
#[component]
pub(crate) fn DayFilm(v: DayVideo, home: String, r: DayRecap, tz: String, close: Callback<()>) -> impl IntoView {
    let recaps = expect_context::<Recaps>();
    let poster = StoredValue::new(v.picture);
    let f = FilmFile::new(v.hash, home, r, tz);
    let FilmFile {
        url,
        playing,
        busy,
        line,
        ready,
        ..
    } = f;
    let can_share = share_sheet::file(&[], "v.mp4", "video/mp4").is_some_and(|f| share_sheet::can_share(&[f]));
    if recaps.play.get_value() {
        recaps.play.set_value(false);
        f.start(FilmStep::Play);
    }
    let words = film_seconds(v.secs, w().recap.day_seconds_one, w().recap.day_seconds_other);
    let (video, screen, secs) = (
        NodeRef::<leptos::html::Video>::new(),
        NodeRef::<leptos::html::Div>::new(),
        f64::from(v.secs),
    );
    view! {
        <div class="dayfilm">
            <div class="stage" node_ref=screen>
                {move || match url.get().filter(|_| playing.get()) {
                    // no sound in it: muted lets it start by itself
                    Some(u) => view! {
                        <video node_ref=video src=u autoplay=true muted=true playsinline=true aria-label=w().recap.the_days_film></video>
                        <PlayBar video=video whole=screen len=Signal::stored(Some(secs)) quiet=Signal::stored(false) />
                    }.into_any(),
                    None => view! {
                        {poster.get_value().map(|h| view! { <Collage hash=h /> })}
                        <button class="bare bigplay" on:click=move |_| f.start(FilmStep::Play) disabled=move || busy.get() aria-label=w().recap.play>{icon::play()}</button>
                    }.into_any(),
                }}
            </div>
            <div class="line1"><p class="what"><b>{words}</b></p><button type="button" class="bare square" aria-label=w().recap.close_the_film title=w().shared.close on:click=move |_| close.run(())>{icon::close()}</button></div>
            <div class="line2">
                <button class="secondary" on:click=move |_| f.start(FilmStep::Save) disabled=move || busy.get()>{icon::save()}{w().shared.save}</button>
                {can_share.then(|| view! { <button class="secondary" on:click=move |_| f.share() disabled=move || busy.get()>{icon::share()}{move || if ready.get() { w().recap.share_now } else { w().recap.share }}</button> })}
                <p class="hint" class:bad=move || line.get().is_some_and(|l| l.1) role="status">{move || line.get().map(|l| l.0)}</p>
            </div>
        </div>
    }
}
