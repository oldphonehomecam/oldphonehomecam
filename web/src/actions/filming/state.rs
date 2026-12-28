//! A recording under way.

use crate::actions::filming::status::Status;
use crate::actions::filming::web_out::WebOut;
use crate::adapters::js;
use crate::models::filming::Why;
use domain::Power;
use leptos::prelude::*;
use protocol::Msg;
use recorder::Rec;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::{HtmlVideoElement, VideoEncoder};

pub(crate) struct Enc {
    pub(crate) encoder: VideoEncoder,
    pub(crate) codec: String,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) _cbs: (Closure<dyn FnMut(JsValue, JsValue)>, js::Handler),
}

pub(crate) struct Filming {
    pub(crate) rec: Rec<WebOut>,
    pub(crate) video: HtmlVideoElement,
    /// `mono()` at start: frame times count from here
    pub(crate) t0: f64,
    pub(crate) next_frame: f64,
    /// `mono()` of the last frame from the camera
    pub(crate) last_frame: f64,
    pub(crate) frames: u64,
    pub(crate) enc: Option<Enc>,
    /// the (height, fps) the encoder runs; the recording says when to change it
    pub(crate) encoding: (u32, u32),
    pub(crate) stopped: bool,
    pub(crate) status: Status,
}

pub(crate) type Shared = Rc<RefCell<Filming>>;

impl Filming {
    /// Stop by itself: the page shows `why` and lets go of the camera.
    pub(crate) fn fail(&mut self, why: Why) {
        if self.stopped {
            return;
        }
        self.stop();
        self.status.failed.set(Some(why));
    }

    /// Stop recording: a recording still open ends where its chunks do.
    pub(crate) fn stop(&mut self) {
        self.stopped = true;
        self.rec.stop();
        self.rec.out.link = None;
        self.status.is_recording.set(false);
    }

    /// New battery or heat readings: the recording lowers or restores the quality; tell the home computer.
    pub(crate) fn set_power(&mut self, p: Power) {
        if p == self.rec.power {
            return;
        }
        self.rec.power = p;
        self.status.power.set(p);
        if let Some(l) = &self.rec.out.link {
            let _ = l.send(&Msg::Power(p));
        }
    }
}
