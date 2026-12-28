//! The line that plays the day's film, and its Save and Share.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::wording::days::day_label;
use crate::actions::wording::lengths::recap_file;
use crate::adapters::{clock, files};
use crate::components::icon;
use crate::locales::{fill, w};
use crate::models::failure::Failure;
use crate::models::stage::{Mode, Sum};
use crate::pages::camera_view::lines::job_line;
use crate::pages::camera_view::save_video::can_share_videos;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// The camera's own film of a finished day, where its home computer made one: a line that plays it.
pub(crate) fn own_film(v: V) -> impl IntoView {
    move || {
        let s = v
            .sum
            .get()
            .filter(|_| v.mode.with(|m| !matches!(m, Mode::Summary(_))))?;
        let template = if s.video.is_some() {
            w().view.film_camera
        } else {
            w().view.picture_camera
        };
        Some(view! {
            <button type="button" class="bare recapline" on:click=move |_| v.play_summary()>
                <span class="pic">{s.url.map(|u| view! { <img src=u alt="" /> })}{s.video.is_some().then(|| view! { <span class="go">{icon::play()}</span> })}</span>
                <span class="t">{fill(template, &[("name", &v.name.get())])}</span>
                <span class="go">{icon::next()}</span>
            </button>
        })
    }
}

/// Save and share that film.
pub(crate) fn film_actions(v: V, s: Sum) -> impl IntoView {
    let job = Memo::new(move |_| v.jobs.with(|j| j.get("summary").cloned().unwrap_or_default()));
    let has_video = s.video.is_some();
    let (name, tz) = (v.name.get_untracked(), v.tz());
    let file = move |ext| recap_file(&name, s.day, &tz, ext);
    let (pic, vid) = (file("jpg"), file("mp4"));
    let url = s.url.clone().unwrap_or_default();
    let save = move |_| {
        if !has_video {
            files::save(&url, &pic);
            return v.done(
                "summary",
                w().video_file.look_in_your_downloads,
                w().video_file.the_picture_is_in_your.into(),
            );
        }
        let vid = vid.clone();
        spawn_local(async move {
            match v.summary_url().await {
                Ok(u) => {
                    files::save(&u, &vid);
                    v.done(
                        "summary",
                        w().video_file.look_in_your_downloads,
                        w().video_file.the_film_is_in_your.into(),
                    );
                }
                Err(e) => v.failed("summary", w().video_file.save_failed, &e),
            }
        });
    };
    let share = move |_| {
        let (pic_name, vid_name, s) = (file("jpg"), file("mp4"), s.clone());
        let title = fill(
            w().video_file.recap_share_title,
            &[
                ("name", &v.name.get_untracked()),
                ("date", &day_label(s.day, &v.tz(), clock::now_ms(), false)),
            ],
        );
        v.share("summary".into(), title, async move || {
            let c = v.client().ok_or(Failure::Unreachable)?;
            Ok(match (s.video, s.pic) {
                (Some(h), _) => files::file(&v.summary_bytes(&h, s.day).await?, &vid_name, "video/mp4"),
                (None, Some(h)) => files::file(&c.fetch(&h).await?, &pic_name, "image/jpeg"),
                _ => None,
            }
            .into_iter()
            .collect())
        });
    };
    let busy = move || job.with(|j| j.busy.is_some());
    let ready = move || job.with(|j| j.ready);
    view! {
        <button class="secondary" disabled=busy on:click=save>{icon::save()}{w().shared.save}</button>
        {can_share_videos().then(|| view! {
            <button class=move || if ready() { "share" } else { "secondary share" } disabled=busy on:click=share>{icon::share()}{move || if busy() { w().video_file.preparing } else if ready() { w().video_file.share_now } else { w().video_file.share }}</button>
        })}
        {job_line(job)}
    }
}
