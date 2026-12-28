//! A camera's voice, and the settings few people change.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::settings::camera_set::CameraSet;
use crate::components::choices::choices;
use crate::components::fold::Fold;
use crate::components::talk::voice_fields::VoiceFields;
use crate::locales::{fill, w};
use crate::pages::camera_settings::layout::CameraForm;
use domain::Between;
use leptos::prelude::*;

pub(crate) fn voice(f: CameraForm) -> impl IntoView {
    let open = RwSignal::new(false);
    let now = f.s.get(|v| v.1.voice);
    let line = Signal::derive(move || match now.get().unwrap_or(protocol::voice::VOLUME) {
        40 => w().camera_settings.quiet.to_string(),
        protocol::voice::VOLUME => w().camera_settings.normal.into(),
        100 => w().camera_settings.loud.into(),
        n => fill(w().camera_settings.volume_percent, &[("n", &n)]),
    });
    view! {
        <Fold title=Signal::stored(w().camera_settings.your_voice_there_2.to_string()) line=line open=open>
            <fieldset class="voice" disabled=f.off>
                <VoiceFields home_id=Signal::derive(move || f.home.info.with(|s| s.id.clone())) id=f.id.get_value() volume=now set=Callback::new(move |v| f.s.choose(CameraSet::Voice(Some(v)))) />
            </fieldset>
        </Fold>
        {f.s.note(9)}
    }
}

/// "10 s", "1 min"
pub(crate) fn secs(s: u32) -> String {
    if s >= 60 && s.is_multiple_of(60) {
        fill(w().retention.min, &[("value", &(s / 60))])
    } else {
        fill(w().camera_settings.s, &[("s", &s)])
    }
}

pub(crate) fn more(f: CameraForm) -> impl IntoView {
    let open = RwSignal::new(false);
    let s = f.s;
    let list =
        |v: &'static [u32], word: fn(u32) -> String| move || v.iter().map(|n| (*n, word(*n), "")).collect::<Vec<_>>();
    let every = || {
        [10, 60, 300]
            .iter()
            .map(|n| (Between::Pictures { every_s: *n }, secs(*n), ""))
            .chain([(Between::Nothing, w().retention.none.to_string(), "")])
            .collect::<Vec<_>>()
    };
    let odd = |b: &Between| match b {
        Between::Pictures { every_s } => secs(*every_s),
        Between::Nothing => w().retention.none.into(),
        Between::Video { .. } => w().camera_settings.low_quality_video.into(),
    };
    view! {
        <Fold title=Signal::stored(w().camera_settings.more.to_string()) line=Signal::stored(w().camera_settings.pictures_a_second_seconds_before.to_string()) open=open>
            {choices(w().camera_settings.pictures_a_second_2, list(&[5, 10, 15, 30], |n| n.to_string()), s.get(|v| v.1.fps), ToString::to_string, f.off, move |n| s.choose(CameraSet::Fps(n)))}
            <p class="hint">{w().retention.fewer_use_less_space_and}</p>
            {s.note(2)}
            {choices(w().camera_settings.a_video_starts_this_long, list(&[0, 5, 10, 20, 30], secs), s.get(|v| v.1.pre_roll_s), |n| secs(*n), f.off, move |n| s.choose(CameraSet::Before(n)))}
            {s.note(3)}
            {choices(w().camera_settings.and_goes_on_this_long, list(&[5, 10, 20, 30], secs), s.get(|v| v.1.post_roll_s), |n| secs(*n), f.off, move |n| s.choose(CameraSet::After(n)))}
            {s.note(4)}
            {choices(w().camera_settings.between_videos_a_picture_every, every, s.get(|v| v.1.between), odd, f.off, move |b| s.choose(CameraSet::Between(b)))}
            {s.note(5)}
        </Fold>
    }
}
