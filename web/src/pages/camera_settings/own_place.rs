//! Where a camera's videos are kept: as the home's, or in places of its own.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::settings::camera_set::{CameraSet, WHERE};
use crate::actions::wording::places::{places_question, places_words};
use crate::components::choices::choices;
use crate::components::fold::Fold;
use crate::components::switch::Switch;
use crate::locales::{fill, w};
use crate::pages::camera_settings::layout::CameraForm;
use domain::StoragePlaces;
use leptos::prelude::*;

/// Its own places, or the home's.
pub(crate) fn own_place(f: CameraForm) -> impl IntoView {
    let CameraForm { ctx, home, s, q, .. } = f;
    let open = RwSignal::new(false);
    let has_cloud = move || home.info.with(|s| s.cloud);
    let homes = move || home.info.with(|s| s.retention.places);
    let own = s.get(|v| v.1.places);
    let words = move |p: StoragePlaces, heading| places_words(p, has_cloud(), heading);
    let line = Signal::derive(move || {
        own.get().map_or_else(
            || fill(w().retention.as_the_home, &[("value", &words(homes(), false))]),
            |p| words(p, true),
        )
    });
    // from what it has now to that; asking first where video goes
    let go = move |to: Option<StoragePlaces>, from: String| {
        let (was, next) = untrack(|| (own.get().unwrap_or_else(homes), to.unwrap_or_else(homes)));
        let name = f.name.get_untracked();
        match untrack(|| places_question(ctx, was, next, has_cloud(), Some(name.as_str()))) {
            Some((text, act)) => q.ask(WHERE, text, act, from, move || {
                s.choose_asked(CameraSet::Own(to));
                q.close();
            }),
            None => s.choose(CameraSet::Own(to)),
        }
    };
    let pick = move |its: bool| go(its.then(|| untrack(homes)), "#cs-where".into());
    let place = move |i: usize, title: &'static str| {
        let on = Signal::derive(move || own.get().is_some_and(|p| [p.camera, p.home, p.cloud][i]));
        // the last one stays: videos have to be kept somewhere
        let last = Memo::new(move |_| {
            on.get()
                && own
                    .get()
                    .is_some_and(|p| u8::from(p.camera) + u8::from(p.home) + u8::from(p.cloud && has_cloud()) == 1)
        });
        let line = Signal::derive(move || {
            if last.get() {
                w().retention.videos_have_to_be_kept.to_string()
            } else {
                String::new()
            }
        });
        let id = format!("cs-place-{i}");
        let sel = StoredValue::new(format!("#{id}"));
        let set = Callback::new(move |to: bool| {
            let Some(mut p) = own.get_untracked() else { return };
            *[&mut p.camera, &mut p.home, &mut p.cloud][i] = to;
            go(Some(p), sel.get_value());
        });
        view! { <Switch id=id title=Signal::stored(title.to_string()) line=line on=on off=Signal::derive(move || f.off.get() || last.get()) set=set /> }
    };
    view! {
        <Fold id="cs-where" title=Signal::stored(w().retention.where_theyre_kept.to_string()) line=line open=open>
            {choices(w().retention.this_cameras_videos, || vec![(false, w().retention.as_the_home_2.into(), ""), (true, w().retention.its_own.into(), "")], Signal::derive(move || own.get().is_some()), |_| String::new(), f.off, pick)}
            <Show when=move || own.get().is_some()>
                {place(1, w().retention.at_home_2)}
                <Show when=has_cloud>{place(2, w().retention.in_the_cloud_2)}</Show>
                {place(0, w().retention.on_the_camera)}
            </Show>
            {q.view(WHERE)}
            <p class="hint">{w().retention.for_how_long_is_the}</p>
        </Fold>
        {s.note(WHERE)}
    }
}
