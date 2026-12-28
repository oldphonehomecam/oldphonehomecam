//! A link to the home computer begins, or ends.

use crate::actions::filming::state::Shared;
use crate::actions::filming::status::Status;
use crate::adapters::clock::sleep;
use crate::adapters::link::Link;
use crate::adapters::storage;
use domain::{CameraSettings, Power};
use leptos::prelude::*;
use protocol::Msg;
use std::rc::Rc;

/// A link ended: no live video, and a moment before the next one, unless the camera stopped (a
/// server that restarts is back by then; trying too early costs `uploader`'s 10 s).
pub(crate) async fn unlinked(me: &Shared, status: Status) {
    let stopped = {
        let mut st = me.borrow_mut();
        st.rec.out.link = None;
        st.rec.set_live(false);
        st.stopped
    };
    status.live.set(false);
    if !stopped {
        sleep(1_500).await;
    }
}

/// In with the home computer: send pieces and power on this link, and take the owner's settings. A
/// new size or rate follows by itself once no recording is open.
pub(crate) fn welcome(me: &Shared, link: &Rc<Link>, settings: Option<CameraSettings>) {
    let mut st = me.borrow_mut();
    st.rec.out.link = Some(link.clone());
    if st.rec.power != Power::default() {
        let _ = link.send(&Msg::Power(st.rec.power));
    }
    let s = settings.unwrap_or(st.rec.settings);
    st.status.between.set(s.between);
    st.rec.settings = s;
    storage::local_set("hc_settings", &serde_json::to_string(&s).unwrap_or_default());
}
