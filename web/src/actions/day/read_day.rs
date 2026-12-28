//! Reads a day's lists, camera by camera.

use crate::actions::day::day_times::{end_of, vids};
use crate::actions::day::day_videos::DayVideos;
use crate::adapters::{cache, clock};
use crate::models::day_list::{Load, Vid};
use domain::{Ms, Recording};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Query;

impl DayVideos {
    /// Ask every camera's list: the whole day, or (`!whole`, today) only what's new since.
    pub(crate) fn read(self, whole: bool) {
        let Some(c) = self.ctx.client.get_untracked() else {
            if self.state.get_untracked() == Load::Loading && !self.ctx.starting.get_untracked() {
                self.state.set(Load::Lost);
            }
            return;
        };
        self.turn.update_value(|t| *t += 1);
        let (mine, day, tz, home_id) = (
            self.turn.get_value(),
            self.day.get_untracked(),
            self.tz(),
            self.home_id(),
        );
        let (end, now) = (end_of(day, &tz), clock::now_ms());
        let cameras = untrack(|| self.cameras());
        // from a little before each one's newest: it may have ended since, or come late
        let from = |camera: &str| {
            let old = self
                .whole_at
                .with_value(|w| w.get(camera).is_none_or(|at| now - at > 300_000));
            let newest = self.newest_known(camera);
            if whole || old {
                (day, true)
            } else {
                (newest.map_or(day, |t| (t - 600_000).max(day)), false)
            }
        };
        let asks: Vec<(String, Ms, bool)> = cameras
            .into_iter()
            .map(|(id, _)| (id.clone(), from(&id).0, from(&id).1))
            .collect();
        spawn_local(async move {
            let got = futures::future::join_all(asks.iter().map(|(camera, from, _)| {
                c.query::<Vec<Recording>>(Query::Recordings {
                    home_id: home_id.clone(),
                    camera: camera.clone(),
                    from: *from,
                    to: end,
                })
            }))
            .await;
            if self.turn.try_get_value() != Some(mine) {
                return;
            }
            let mut recordings: Vec<Recording> = self.known();
            let (mut failed, mut why) = (vec![], String::new());
            for ((camera, from, all), r) in asks.into_iter().zip(got) {
                match r {
                    Ok(new) => {
                        recordings.retain(|p| p.camera != camera || p.start < from);
                        recordings.extend(new.into_iter().filter(|p| p.start >= from));
                        if all {
                            self.whole_at.update_value(|w| {
                                w.insert(camera, now);
                            });
                        }
                    }
                    Err(e) => {
                        failed.push(camera);
                        why = e;
                    }
                }
            }
            if why == "disconnected" {
                if self.state.get_untracked() == Load::Loading {
                    self.state.set(Load::Lost);
                }
                return;
            }
            let none = !failed.is_empty() && recordings.is_empty();
            self.failed.set(failed);
            if none && self.state.get_untracked() != Load::Ready {
                self.state
                    .set(Load::Failed(crate::actions::wording::reasons::reason_sentence(&why)));
                return;
            }
            cache::put(&cache::videos_key(&home_id, day), &recordings);
            self.arrived(vids(recordings, day, end, &tz));
        });
    }

    /// Everything known of the day, shown or waiting.
    pub(crate) fn known(self) -> Vec<Recording> {
        let of = |v: &Vec<Vid>| v.iter().map(|v| v.p.clone()).collect();
        self.waiting
            .with_untracked(|w| w.as_ref().map(of))
            .unwrap_or_else(|| self.all.with_untracked(of))
    }

    pub(crate) fn newest_known(self, camera: &str) -> Option<Ms> {
        let of = |v: &Vec<Vid>| v.iter().find(|v| v.p.camera == camera).map(|v| v.p.start);
        self.waiting
            .with_untracked(|w| w.as_ref().map(of))
            .unwrap_or_else(|| self.all.with_untracked(of))
    }
}
