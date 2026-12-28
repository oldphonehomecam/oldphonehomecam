//! The two lines under the stage: what it shows, and what can be done.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::adapters::android;
use crate::components::icon;
use crate::components::talk::button::Talk;
use crate::locales::w;
use crate::models::stage::Mode;
use crate::models::video_job::Job;
use crate::pages::camera_view::film_line::film_actions;
use crate::pages::camera_view::state::V;
use crate::pages::camera_view::video_buttons::actions;
use leptos::prelude::*;

/// Under the picture, and staying with it: what it shows, and the videos before and after.
pub(crate) fn line_one(v: V) -> impl IntoView {
    let shows = Memo::new(move |_| v.shows());
    let live = move || v.mode.with(|m| *m == Mode::Live) && v.frame.get();
    let on = Memo::new(move |_| v.video_on());
    let beside = move |later: bool| {
        Memo::new(move |_| {
            on.with(|p| {
                p.as_ref()
                    .is_some_and(|p| v.d.beside(p, v.listed().as_deref(), later).is_some())
            })
        })
    };
    let (earlier, later) = (beside(false), beside(true));
    let any = move || shows.with(|s| !s.0.is_empty() || !s.1.is_empty());
    view! {
        <Show when=any>
            <div class="line1">
                <p class="what" class:live=live><b>{move || shows.get().0}</b>{move || shows.get().1}</p>
                <Show when=move || on.with(Option::is_some)>
                    <div class="step">
                        <button class="quiet" disabled=move || !earlier.get() on:click=move |_| v.step(false)>{icon::back()}{w().view.earlier}</button>
                        <button class="quiet" disabled=move || !later.get() on:click=move |_| v.step(true)>{w().view.later}{icon::next()}</button>
                    </div>
                </Show>
            </div>
        </Show>
    }
}

/// What can be done to it: talk while live; save, share or delete a video; and the way to live.
pub(crate) fn line_two(v: V) -> impl IntoView {
    let ctx = v.ctx;
    let talks = Memo::new(move |_| {
        ctx.owner.get()
            && !android::in_app()
            && v.camera.with(|c| {
                c.as_ref()
                    .is_some_and(|c| c.talks && !v.home.camera_fixed_from_here(ctx, &c.id))
            })
    });
    let is_live = Memo::new(move |_| v.mode.with(|m| *m == Mode::Live));
    let can_go_live = Memo::new(move |_| !is_live.get() && v.blocked().is_none());
    let on = Memo::new(move |_| v.video_on());
    let row = move || {
        if let Some(p) = on.get() {
            return Some(actions(v, p).into_any());
        }
        if let Mode::Summary(_) = v.mode.get() {
            return v.sum.get().map(|s| film_actions(v, s).into_any());
        }
        (is_live.get() && talks.get())
            .then(|| view! { <Talk home_id=v.home_id() id=v.id.get() name=v.name /> }.into_any())
    };
    view! {
        <div class="line2">
            {row}
            <Show when=move || can_go_live.get() && !v.confirm.is_open()><button class="golive" on:click=move |_| v.go_live()>{w().watch.live}</button></Show>
        </div>
    }
}

/// A job's message: progress, done, or what went wrong.
pub(crate) fn job_line(job: Memo<Job>) -> impl IntoView {
    move || {
        job.with(|j| {
            (!j.line.is_empty())
                .then(|| view! { <p class=format!("jobmsg {}", j.tone) role="status">{j.line.clone()}</p> })
        })
    }
}
