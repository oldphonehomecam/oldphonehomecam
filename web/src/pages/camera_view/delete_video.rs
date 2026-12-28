//! Deletes a video; the next one takes its place.

use crate::actions::day::go_to_video::focus_vid;
use crate::actions::wording::times::hm;
use crate::adapters::clock;
use crate::adapters::page::focus_soon;
use crate::locales::{fill, w};
use crate::models::stage::Mode;
use crate::models::video_job::{Job, VideoJob};
use crate::pages::camera_view::state::V;
use domain::Recording;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Action;

impl V {
    pub(crate) fn delete(self, p: Recording) {
        let Some(c) = self.client() else { return };
        let time = hm(p.start, &self.tz());
        self.job(&p.id, |j| {
            *j = Job {
                busy: Some(VideoJob::Delete),
                ..Job::default()
            }
        });
        let a = Action::DeleteRecording {
            home_id: self.home_id(),
            camera: p.camera.clone(),
            recording: p.id.clone(),
        };
        spawn_local(async move {
            let r = c.act(a).await;
            if !self.alive() {
                return;
            }
            match r {
                Ok(()) => {
                    self.saving.jobs.update(|j| {
                        j.remove(&p.id);
                    });
                    // the next one takes its place on the stage, still: the older, else the newer
                    let camera = untrack(|| self.listed());
                    let next = self
                        .d
                        .beside(&p, camera.as_deref(), false)
                        .or_else(|| self.d.beside(&p, camera.as_deref(), true));
                    self.saving.confirm.close();
                    self.d.gone(&p.camera, &p.id);
                    self.ctx
                        .frame
                        .say(fill(w().video_file.deleted_the_video, &[("time", &time)]), false);
                    // the question's step is gone from the history first: else the address written next lands on it
                    for _ in 0..50 {
                        if !self.saving.confirm.is_open_now() {
                            break;
                        }
                        clock::sleep(20).await;
                    }
                    if let Some(v) = next {
                        let p = v.p.clone();
                        self.show_video(v, false);
                        request_animation_frame(move || {
                            focus_vid(&p);
                        });
                    } else {
                        self.halt();
                        self.reset(Mode::Idle);
                        self.follow_address();
                        focus_soon("#list-empty");
                    }
                }
                Err(e) => {
                    self.failed(&p.id, w().video_file.delete_failed, &e.into());
                    focus_soon(".askbox .keep");
                }
            }
        });
    }
}
