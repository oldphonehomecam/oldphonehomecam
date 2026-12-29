//! A camera, live or on a day, as its page opens: which camera, which day, which video first.

use crate::actions::day::day_times::day_ms;
use crate::actions::day::day_videos::DayVideos;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::clock;
use crate::adapters::home_clock::midnight;
use crate::models::stage::Then;
use crate::models::want::Want;
use crate::pages::camera_view::follow::follow;
use crate::pages::camera_view::follow_page::follow_page;
use crate::pages::camera_view::layout::view_of;
use crate::pages::camera_view::nav::Nav;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;

#[component]
#[allow(clippy::needless_pass_by_value, reason = "Leptos props are owned")]
pub(crate) fn CameraView(home: HomeCtx, want: Want, nav: Nav) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let id = RwSignal::new(want.camera.clone());
    let camera = Memo::new(move |_| {
        home.info.with(|s| {
            s.cameras
                .iter()
                .find(|c| id.with(|id| c.id == *id) && !c.pending)
                .cloned()
        })
    });
    let name = Memo::new(move |prev: Option<&String>| {
        camera
            .with(|c| c.as_ref().map(|c| c.name.clone()))
            .or_else(|| prev.cloned())
            .unwrap_or_default()
    });
    let tz = home.info.with_untracked(|s| s.tz.clone());
    let today = midnight(clock::now_ms(), &tz);
    let start = want
        .day
        .as_deref()
        .and_then(|d| day_ms(d, &tz))
        .filter(|&d| d <= today)
        .unwrap_or(today);
    let v = V::new(ctx, home, id, camera, name, DayVideos::follow(ctx, home, start), nav.at);
    v.all.set(want.all);
    v.then.set_value(
        want.video
            .clone()
            .map(|id| Then::Video(id, want.play))
            .or_else(|| (start != today).then_some(Then::Newest)),
    );
    follow(v, nav, want.video.is_none() && start == today);
    follow_page(v, nav);
    view_of(v, nav)
}
