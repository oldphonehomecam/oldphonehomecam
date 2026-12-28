//! What's in the way, or what the camera keeps: the band's second line.

use crate::actions::filming::this_camera::ThisCamera;
use crate::actions::wording::reasons::reason;
use crate::actions::wording::refusals::refusal;
use crate::actions::wording::this_camera::keeps_words;
use crate::locales::{fill, w};
use crate::models::camera_page::OffNote;
use crate::models::failure::Failure;
use crate::models::filming::{Conn, Why};
use leptos::prelude::*;
use protocol::Reason;

impl ThisCamera {
    /// The band's second line, and whether it says what's in the way.
    pub(crate) fn second(self) -> (bool, String) {
        let s = self.status;
        let home = self.home_name.get();
        if let Some(note) = self.off_note.get().filter(|_| !self.on.get()) {
            let line = match note {
                OffNote::Stopped => w().camera_page.you_stopped_it_nothing_is.to_string(),
                OffNote::Failed(Why::Gone) => w().camera_trouble.the_camera_was_unplugged_or.into(),
                OffNote::Failed(Why::NoVideo) => w().camera_trouble.the_camera_gave_no_video.into(),
                OffNote::Failed(Why::Replaced) => w().camera_trouble.it_was_started_again_somewhere.into(),
                OffNote::Failed(Why::Removed) => fill(w().camera_trouble.removed, &[("home", &home)]),
                OffNote::Failed(Why::Encoder(e)) => {
                    fill(w().camera_trouble.this_browser_couldnt_make_the, &[("e", &reason(&e))])
                }
                OffNote::NotIn { was: true } => fill(w().camera_trouble.not_in_any_more_nobody, &[("home", &home)]),
                OffNote::NotIn { was: false } => fill(w().camera_trouble.not_in_nobody_sees_its, &[("home", &home)]),
            };
            return (false, line);
        }
        if let Some(e) = s.storage.get() {
            return (
                true,
                if e == Failure::NoRoom {
                    w().camera_trouble.this_device_is_full_make.into()
                } else {
                    fill(w().camera_trouble.it_cant_save_videos_on, &[("e", &reason(&e))])
                },
            );
        }
        let to = if self.lan.get() {
            w().camera_page.the_home
        } else {
            w().camera_page.the_cloud
        };
        let away = matches!(s.conn.get(), Conn::Away);
        if s.full() {
            return (
                true,
                if away {
                    fill(w().camera_trouble.disk_full_offline, &[("to", &to)])
                } else {
                    w().camera_trouble.disk_full.into()
                },
            );
        }
        match s.conn.get() {
            Conn::Waiting => (true, w().camera_trouble.one_step_left_on_your.into()),
            Conn::Away => (true, fill(w().camera_trouble.it_cant_reach_it_keeps, &[("to", &to)])),
            Conn::Refused(Reason::OtherVersion) => (true, w().camera_trouble.this_page_is_out_of.into()),
            Conn::Refused(Reason::NotAtHome) => (true, w().camera_trouble.this_device_isnt_on_the.into()),
            Conn::Refused(e) => (
                true,
                fill(
                    if self.lan.get() {
                        w().camera_trouble.refused_home
                    } else {
                        w().camera_trouble.refused_cloud
                    },
                    &[("error", &refusal(&e, w()))],
                ),
            ),
            _ if s.is_recording.get() => (false, w().camera_page.something_is_moving.into()),
            Conn::Looking | Conn::Off => (false, w().camera_page.connecting.into()),
            Conn::In(_) => (false, keeps_words(s.between.get())),
        }
    }
}
