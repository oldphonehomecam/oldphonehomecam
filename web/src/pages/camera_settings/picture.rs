//! A camera's quality, what it says of who moves, and how its picture is turned.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::settings::camera_set::{CameraSet, LOOK, QUALITY};
use crate::components::choices::choices;
use crate::components::fold::Fold;
use crate::components::switch::Switch;
use crate::locales::{fill, w};
use crate::pages::camera_settings::for_all::ForAll;
use crate::pages::camera_settings::layout::CameraForm;
use domain::Orientation;
use leptos::prelude::*;

pub(crate) fn quality(f: CameraForm) -> impl IntoView {
    let all = ForAll::new(f);
    let list = || {
        vec![
            (480, w().camera_settings.low.into(), "480p"),
            (720, w().camera_settings.medium.into(), "720p"),
            (1080, w().camera_settings.high.into(), "1080p"),
        ]
    };
    view! {
        <div id="cs-quality">{choices(w().camera_settings.quality, list, f.s.get(|v| v.1.max_height), |h| fill(w().camera_settings.resolution, &[("n", h)]), f.off, move |h| f.s.choose(CameraSet::Height(h)))}</div>
        {all.note(QUALITY)}
    }
}

/// Say what moves: where its home computer can.
pub(crate) fn looks(f: CameraForm) -> impl IntoView {
    let all = ForAll::new(f);
    let can = Memo::new(move |_| {
        f.camera.with(|c| c.as_ref().is_some_and(|c| c.recognises))
            || f.s.now().1.recognise
            || f.s.stored.with(|v| v.1.recognise)
    });
    view! {
        <Show when=move || can.get()>
            <li>
                <Switch id="cs-look" title=Signal::stored(w().camera_settings.say_what_moves_2.to_string()) line=Signal::stored(w().camera_settings.a_person_a_pet_a.to_string())
                    on=f.s.get(|v| v.1.recognise) off=f.off set=Callback::new(move |on| f.s.choose(CameraSet::Look(on))) />
                {all.note(LOOK)}
            </li>
        </Show>
    }
}

pub(crate) fn orientation() -> [(Option<Orientation>, &'static str); 5] {
    [
        (None, w().camera_settings.turns_with_the_camera),
        (Some(Orientation::Up), w().camera_settings.fixed_standing_up),
        (Some(Orientation::Left), w().camera_settings.fixed_on_its_left_side),
        (Some(Orientation::Right), w().camera_settings.fixed_on_its_right_side),
        (Some(Orientation::Down), w().camera_settings.fixed_upside_down),
    ]
}

pub(crate) fn turned(f: CameraForm) -> impl IntoView {
    let open = RwSignal::new(false);
    let now = f.s.get(|v| v.1.orientation);
    let words = |s: Option<Orientation>| {
        orientation()
            .iter()
            .find(|x| x.0 == s)
            .map_or_default(|x| x.1.to_string())
    };
    view! {
        <Fold title=Signal::stored(w().camera_settings.if_the_picture_is_turned.to_string()) line=Signal::derive(move || words(now.get())) open=open>
            <p class="hint">{w().camera_settings.fix_it_if_the_video}</p>
            {choices(w().camera_settings.the_picture, || orientation().iter().map(|(s, w)| (*s, (*w).to_string(), "")).collect(), now, |_| String::new(), f.off, move |s| f.s.choose(CameraSet::Orientation(s)))}
        </Fold>
        {f.s.note(8)}
    }
}
