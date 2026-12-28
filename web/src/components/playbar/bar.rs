//! The controls over a recording: play and pause, 10 seconds back and on, and a line to go anywhere in it. The
//! browser's own wait until all of a video is here before they show its length; these know it from the start,
//! and what isn't here yet is fetched when it's asked for.

use crate::adapters::player::buffer::ranges;
use crate::adapters::{clock, video_element};
use leptos::html::{Div, Video};
use leptos::prelude::*;

/// they hide this long after the last touch, while it plays
pub(crate) const SHOWN_MS: i64 = 3_000;

/// What the video says of itself, read a few times a second.
#[derive(Clone, PartialEq, Default)]
pub(crate) struct PlayState {
    pub(crate) at: f64,
    pub(crate) paused: bool,
    /// it would play, and what comes next isn't here yet
    pub(crate) waits: bool,
    /// seconds; 0 until known
    pub(crate) len: f64,
    /// what is here already: from, to
    pub(crate) here: Vec<(f64, f64)>,
}

pub(crate) fn state_of(v: &web_sys::HtmlVideoElement, len: Option<f64>) -> PlayState {
    let d = v.duration();
    PlayState {
        at: v.current_time(),
        paused: v.paused(),
        waits: !v.paused() && v.ready_state() < 3,
        len: if d.is_finite() && d > 0.0 {
            d
        } else {
            len.unwrap_or(0.0)
        },
        here: ranges(&v.buffered()),
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Bar {
    pub(crate) video: NodeRef<Video>,
    /// what fills the screen: the video with these controls
    pub(crate) whole: NodeRef<Div>,
    pub(crate) len: Signal<Option<f64>>,
    pub(crate) now: RwSignal<PlayState>,
    /// the line is held here
    pub(crate) held: RwSignal<Option<f64>>,
    pub(crate) shown: RwSignal<bool>,
    pub(crate) touched: StoredValue<i64>,
    /// the last tap: when, and on which half
    pub(crate) tap: StoredValue<(i64, bool)>,
    /// "10 s" at a side, after a jump
    pub(crate) jumped: RwSignal<Option<bool>>,
}

impl Bar {
    pub(crate) fn read(self) {
        let Some(v) = self.video.try_get_untracked().flatten() else {
            return;
        };
        let s = state_of(&v, self.len.get_untracked());
        let rests = s.paused || s.waits;
        let over = self.held.with_untracked(Option::is_none)
            && !rests
            && clock::now_ms() - self.touched.get_value() > SHOWN_MS;
        if self.now.with_untracked(|n| *n != s) {
            self.now.set(s);
        }
        // over a picture that stands still they stay
        if self.shown.get_untracked() == over && (over || rests) {
            self.shown.set(!over);
        }
    }

    pub(crate) fn poke(self) {
        self.touched.set_value(clock::now_ms());
        if !self.shown.get_untracked() {
            self.shown.set(true);
        }
    }

    pub(crate) fn toggle(self) {
        self.poke();
        if let Some(v) = self.video.get_untracked() {
            if v.paused() {
                video_element::play(&v);
            } else {
                let _ = v.pause();
            }
            self.read();
        }
    }

    pub(crate) fn seek(self, to: f64) {
        self.poke();
        let Some(v) = self.video.get_untracked() else { return };
        let ended = v.ended();
        let len = self.now.with_untracked(|n| n.len);
        v.set_current_time(to.clamp(0.0, (len - 0.1).max(0.0)));
        if ended {
            video_element::play(&v);
        }
        self.read();
    }
}
