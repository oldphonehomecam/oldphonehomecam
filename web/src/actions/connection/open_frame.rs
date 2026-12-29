//! The frame, and what goes on across pages.

use crate::actions::connection::watching::Watching;
use crate::actions::frame::Frame;
use crate::adapters::android::is_android_embedded;
use crate::adapters::me::me;
use crate::adapters::page::before_leaving;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// The frame every page shares, provided to them, with what goes on across pages: the connection, and
/// the question before unsaved changes are lost.
pub(crate) fn open_frame() -> Frame {
    let frame = Frame::new(is_android_embedded());
    provide_context(frame);
    // here, not in a page: going to Settings and back keeps the connection and what it brought
    provide_context(Watching::new(frame));
    let unload = before_leaving(move || frame.is_dirty());
    on_cleanup(move || unload.remove());
    spawn_local(async move {
        if let Ok(me) = me().await {
            frame.lan.set(me.at_home());
            frame.cloud_signed_in.set(me.logged_in());
        }
    });
    frame
}
