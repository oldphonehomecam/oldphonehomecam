//! Talking to whoever is near a camera (docs/design/02-camera-view.md, Talk): the owner holds the button,
//! speaks, lets go, and the camera plays it. A quick tap starts it too, and the next one sends it, for who
//! can't hold a button.

use crate::actions::state::ctx::Ctx;
use crate::adapters::clock::{mono, sleep};
use crate::adapters::microphone::Mic;
use crate::locales::{fill, w};
use crate::models::sound::NoMic;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::voice::MAX_S;

/// Held at least this long, letting go sends it; shorter is a tap, and it goes on.
pub(crate) const HOLD_S: f64 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TalkNow {
    Idle,
    /// waiting for the microphone (or for the person to allow it)
    Opening,
    Speaking,
    Sending,
    Playing,
}

#[derive(Clone, Copy)]
pub(crate) struct Talking {
    pub(crate) ctx: Ctx,
    pub(crate) home_id: StoredValue<String>,
    pub(crate) id: StoredValue<String>,
    pub(crate) name: Memo<String>,
    pub(crate) now: RwSignal<TalkNow>,
    /// the button is down
    pub(crate) held: RwSignal<bool>,
    /// when it went down
    pub(crate) since: StoredValue<f64>,
    /// seconds spoken
    pub(crate) secs: RwSignal<u32>,
    pub(crate) mic: StoredValue<Option<Mic>, LocalStorage>,
    /// how it went, and whether that's a problem
    pub(crate) line: RwSignal<Option<(String, bool)>>,
}

impl Talking {
    pub(crate) fn tell(self, text: String, bad: bool) {
        self.ctx.frame.say(text.clone(), bad);
        self.line.try_set(Some((text, bad)));
    }

    /// The button goes down: start, or, when it went on after a tap, send.
    pub(crate) fn press(self) {
        match self.now.get_untracked() {
            TalkNow::Idle => {}
            TalkNow::Speaking => return self.send(),
            _ => return,
        }
        self.held.set(true);
        self.since.set_value(mono());
        self.line.set(None);
        self.now.set(TalkNow::Opening);
        spawn_local(async move {
            let opened = Mic::open().await;
            // the page moved on: the microphone goes with `opened`
            if self.now.try_get_untracked() != Some(TalkNow::Opening) {
                return;
            }
            match opened {
                Ok(m) => {
                    self.mic.set_value(Some(m));
                    self.secs.set(0);
                    self.now.set(TalkNow::Speaking);
                    self.count().await;
                }
                Err(e) => {
                    self.now.set(TalkNow::Idle);
                    let why = match e {
                        NoMic::Blocked => w().talk.your_browser_blocks_the_microphone,
                        NoMic::Missing => w().talk.this_device_has_no_microphone,
                        NoMic::Insecure => w().talk.browsers_allow_the_microphone_only,
                        NoMic::Failed => w().talk.the_microphone_didnt_start_try,
                    };
                    self.tell(fill(w().talk.mic_error, &[("why", &why)]), true);
                }
            }
        });
    }

    /// The seconds on the button; at the most a message holds, it's sent.
    pub(crate) async fn count(self) {
        let from = mono();
        while self.now.try_get_untracked() == Some(TalkNow::Speaking) {
            let s = mono() - from;
            if s >= f64::from(MAX_S) {
                return self.send();
            }
            self.secs.set(s as u32);
            sleep(200).await;
        }
    }

    /// The button comes up.
    pub(crate) fn release(self) {
        if self.held.get_untracked() {
            self.held.set(false);
            if self.now.get_untracked() == TalkNow::Speaking && mono() - self.since.get_value() >= HOLD_S {
                self.send();
            }
        }
    }

    /// Forget what was said.
    pub(crate) fn cancel(self) {
        self.held.set(false);
        if matches!(self.now.get_untracked(), TalkNow::Opening | TalkNow::Speaking) {
            self.mic.set_value(None);
            self.now.set(TalkNow::Idle);
            self.ctx.frame.say(w().talk.canceled, false);
        }
    }
}
