//! Turns this device's camera off.

use crate::actions::filming::left_camera::ON;
use crate::actions::filming::this_camera::ThisCamera;
use crate::adapters::page::focus_soon;
use crate::adapters::storage;
use crate::locales::w;
use crate::models::camera_page::OffNote;
use leptos::prelude::*;

impl ThisCamera {
    /// The camera is off: let go of it, say why, and show the preview again.
    pub(crate) fn let_go(self, note: OffNote) {
        self.running.set_value(None);
        self.turned(false);
        self.status.reset();
        self.off_note.set(Some(note));
        self.details.set(false);
        self.show();
        focus_soon("#camera-start");
    }

    pub(crate) fn stop(self) {
        storage::local_set(ON, "");
        self.let_go(OffNote::Stopped);
        self.frame.say(w().camera_page.camera_off, false);
    }
}
