//! What opens from a home of the first page: a camera, a video, a day; and the camera the address
//! asked for.

use crate::actions::recap::recaps::Recaps;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::home_clock::stamp;
use crate::models::day_list::Vid;
use crate::models::want::Want;
use domain::Ms;
use leptos::prelude::*;

/// What a tap opens from a home.
pub(crate) struct Opens {
    pub(crate) camera: Callback<String>,
    pub(crate) video: Callback<Vid>,
    pub(crate) day: Callback<Ms>,
}

impl Opens {
    pub(crate) fn new(home: HomeCtx, open: Callback<(HomeCtx, Want)>, recaps: Recaps) -> Self {
        let camera = Callback::new(move |id: String| {
            open.run((
                home,
                Want {
                    camera: id,
                    ..Want::default()
                },
            ));
        });
        let video = Callback::new(move |v: Vid| open.run((home, Want::video(&v, None, true))));
        let day = Callback::new(move |day: Ms| {
            recaps.show(
                home,
                stamp(day, &home.info.with_untracked(|s| s.tz.clone()), false),
                false,
            );
        });
        Self { camera, video, day }
    }
}

/// A camera of this home the address asked for opens.
pub(crate) fn open_wanted(home: HomeCtx, wanted: RwSignal<Option<Want>>, show: Callback<(HomeCtx, Want)>) {
    Effect::new(move |_| {
        let Some(w) = wanted.get() else { return };
        if home
            .info
            .with(|s| s.cameras.iter().any(|c| c.id == w.camera && !c.pending))
        {
            wanted.set(None);
            show.run((home, w));
        }
    });
}
