//! Save, Share and Delete under a video.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::ask_day::is_recording;
use crate::actions::wording::days::day_label;
use crate::actions::wording::times::hm;
use crate::adapters::home_clock::stamp;
use crate::adapters::{clock, files};
use crate::components::ask::Ask;
use crate::components::icon;
use crate::locales::{fill, w};
use crate::models::video_job::VideoJob;
use crate::pages::camera_view::lines::job_line;
use crate::pages::camera_view::save_video::can_share_videos;
use crate::pages::camera_view::state::V;
use crate::services::file_name::file_name;
use domain::Recording;
use leptos::prelude::*;

/// Save, Share and Delete (the owner) of the video on the stage, or Delete's question.
pub(crate) fn actions(v: V, p: Recording) -> impl IntoView {
    let ctx = v.ctx;
    let job = {
        let id = p.id.clone();
        Memo::new(move |_| v.jobs.with(|j| j.get(&id).cloned().unwrap_or_default()))
    };
    let off = move || !ctx.connected.get() || v.camera.with(Option::is_none);
    let busy = Signal::derive(move || job.with(|j| j.busy.is_some()));
    let time = hm(p.start, &v.tz());
    let label = |template| fill(template, &[("time", &time)]);
    let (sl, shl, dl) = (
        label(w().video_file.save_video),
        label(w().video_file.share_video),
        label(w().video_file.delete_video),
    );
    let error = Signal::derive(move || job.with(|j| if j.tone == "err" { j.line.clone() } else { String::new() }));
    move || {
        let (p, sl, shl, dl) = (p.clone(), sl.clone(), shl.clone(), dl.clone());
        if v.confirm.is_open() && ctx.owner.get() {
            return view! {
                <Ask question=w().video_file.delete_this_video_everywhere_it keep=w().shared.keep_it act=w().shared.delete acting=w().video_file.deleting busy=busy error=error off=Signal::derive(off)
                    on_keep=Callback::new(move |()| v.confirm.close()) on_act=Callback::new(move |()| v.delete(p.clone())) />
            }
            .into_any();
        }
        let keep = if p.open {
            // one with no end yet can't be saved
            let q = p;
            view! { <p class="hint">{move || if is_recording(v.d, &q) { w().video_file.you_can_save_it_when } else { w().view.the_end_is_missing_so }}</p> }.into_any()
        } else {
            let (p2, p3) = (p.clone(), p.clone());
            let share = can_share_videos().then(|| {
                let title = fill(w().video_file.share_title, &[("name", &v.name.get_untracked()), ("date", &day_label(p.start, &v.tz(), clock::now_ms(), false)), ("time", &hm(p.start, &v.tz()))]);
                let ready = move || job.with(|j| j.ready);
                view! {
                    <button class=move || if ready() { "share" } else { "secondary share" } disabled=move || off() || busy.get() aria-busy=move || busy.get().to_string() aria-label=shl
                        on:click=move |_| {
                            let (p, file) = (p3.clone(), file_name(&v.name.get_untracked(), &stamp(p3.start, &v.tz(), true), "mp4"));
                            v.share(p.id.clone(), title.clone(), async move || Ok(files::file(&v.video_bytes(&p).await?, &file, "video/mp4").into_iter().collect()));
                        }>
                        {icon::share()}{move || if job.with(|j| j.busy == Some(VideoJob::Share)) { w().video_file.preparing } else if ready() { w().video_file.share_now } else { w().video_file.share }}
                    </button>
                }
            });
            view! {
                <button class="secondary" disabled=move || off() || busy.get() aria-busy=move || busy.get().to_string() aria-label=sl on:click=move |_| v.save(p2.clone())>
                    {icon::save()}{move || if job.with(|j| j.busy == Some(VideoJob::Save)) { w().video_file.saving } else { w().shared.save }}
                </button>
                {share}
            }
            .into_any()
        };
        view! {
            {keep}
            <Show when=move || ctx.owner.get()>
                <button class="quiet del" id="cv-del" disabled=off aria-label=dl.clone() on:click=move |_| v.confirm.open()>{w().shared.delete}</button>
            </Show>
            {job_line(job)}
        }
        .into_any()
    }
}
