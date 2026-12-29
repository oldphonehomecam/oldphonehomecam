//! Talks to the home computer while the camera runs.

use crate::actions::filming::linked::unlinked;
use crate::actions::filming::send_pieces::count;
use crate::actions::filming::state::Shared;
use crate::actions::filming::status::Status;
use crate::adapters::clock::sleep;
use crate::adapters::device_key::DeviceKey;
use crate::adapters::link::Link;
use crate::adapters::outbox::waiting::Outbox;
use crate::adapters::speaker::Speaker;
use crate::adapters::video_element::VideoElement;
use crate::models::filming::Conn;
use leptos::prelude::*;
use std::rc::Rc;

/// Talks to the home computer: hello and the key's proof, then the exchange every camera follows
/// (`recorder::upload`): settings, sending what the outbox holds, live requests. Ends when the
/// camera stops.
/// `fresh`: a person started it (not turned back on after a reload): it may ask again to join a
/// home whose owner removed it.
pub(crate) async fn uploader(
    me: Shared,
    outbox: Outbox,
    name: String,
    key: DeviceKey,
    speaker: Option<Rc<Speaker>>,
    mut fresh: bool,
) {
    let (home_id, camera, status, video) = {
        let st = me.borrow();
        (
            st.rec.home_id.clone(),
            st.rec.camera.clone(),
            st.status,
            st.video.clone(),
        )
    };
    let mut u = Uploader {
        me,
        outbox,
        name,
        key,
        speaker,
        home_id,
        camera,
        status,
        video,
        approving: false,
    };
    while !u.stopped() {
        count(&u.outbox, status).await;
        if !u.approving && status.conn.get_untracked() != Conn::Away {
            status.conn.set(Conn::Looking);
        }
        let (link, mut inc) = match Link::camera(&u.home_id).await {
            Ok(l) => l,
            Err(e) => {
                leptos::logging::warn!("camera: can't reach the home: {e:?}");
                status.conn.set(Conn::Away);
                sleep(10_000).await;
                continue;
            }
        };
        let link = Rc::new(link);
        u.hello(&link, fresh).await;
        fresh = false;
        u.exchange(&link, &mut inc).await;
        unlinked(&u.me, status).await;
    }
    status.conn.set(Conn::Off);
}

/// A running camera, as it talks to the home computer.
pub(crate) struct Uploader {
    pub(crate) me: Shared,
    pub(crate) outbox: Outbox,
    pub(crate) name: String,
    pub(crate) key: DeviceKey,
    pub(crate) speaker: Option<Rc<Speaker>>,
    pub(crate) home_id: String,
    pub(crate) camera: String,
    pub(crate) status: Status,
    pub(crate) video: VideoElement,
    /// it waits for the owner's yes
    pub(crate) approving: bool,
}

impl Uploader {
    pub(crate) fn stopped(&self) -> bool {
        self.me.borrow().stopped
    }
}
