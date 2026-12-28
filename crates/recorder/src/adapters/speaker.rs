//! What the owner says, between the link's thread and the one that plays it: one at a time.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use protocol::voice::BUSY;
use protocol::{Msg, Said};

use crate::models::voice::Voice;

#[derive(Default)]
struct State {
    pub(crate) waiting: Option<(u32, Voice)>,
    /// the one given to the player, until it says how that went
    given: Option<u32>,
    playing: bool,
    /// for the home
    pub(crate) answers: Vec<Msg>,
}

pub(crate) struct Heard {
    /// this camera can play them
    pub talks: bool,
    state: Mutex<State>,
    came: Condvar,
}

impl Heard {
    pub fn new(talks: bool) -> Self {
        Self {
            talks,
            state: Mutex::default(),
            came: Condvar::new(),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// One came from the home.
    pub fn hear(&self, id: u32, voice: Voice) {
        let mut s = self.state();
        if s.playing || s.waiting.is_some() {
            s.answers.push(Msg::Said(Said {
                id,
                error: Some(BUSY.into()),
            }));
        } else {
            s.waiting = Some((id, voice));
            self.came.notify_one();
        }
    }

    /// The player asks for the next one.
    pub fn next(&self, wait: Duration) -> Option<Voice> {
        let mut s = self.state();
        s.playing = false;
        if s.waiting.is_none() {
            s = self
                .came
                .wait_timeout(s, wait)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        let (id, voice) = s.waiting.take()?;
        s.given = Some(id);
        s.playing = true;
        drop(s);
        Some(voice)
    }

    /// The player's word on the one it got.
    pub fn answer(&self, error: Option<String>) {
        let mut s = self.state();
        if let Some(id) = s.given.take() {
            s.answers.push(Msg::Said(Said { id, error }));
        }
    }

    /// The answers to send now.
    pub fn answers(&self) -> Vec<Msg> {
        std::mem::take(&mut self.state().answers)
    }
}
