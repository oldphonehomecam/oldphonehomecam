//! What the owner says, between the link's thread and the one that plays it: one at a time.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use protocol::voice::BUSY;
use protocol::Msg;

/// A message to play.
pub struct Voice {
    /// percent
    pub volume: u8,
    /// one channel, [`protocol::voice::RATE`] samples a second
    pub pcm: Vec<i16>,
}

#[derive(Default)]
struct State {
    waiting: Option<(u32, Voice)>,
    /// the one given to the player, until it says how that went
    given: Option<u32>,
    playing: bool,
    /// for the home
    answers: Vec<Msg>,
}

pub(crate) struct Heard {
    /// this camera can play them
    pub talks: bool,
    state: Mutex<State>,
    came: Condvar,
}

impl Heard {
    pub fn new(talks: bool) -> Self {
        Self { talks, state: Mutex::default(), came: Condvar::new() }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// One came from the home.
    pub fn hear(&self, id: u32, voice: Voice) {
        let mut s = self.state();
        if s.playing || s.waiting.is_some() {
            s.answers.push(Msg::Said { id, error: Some(BUSY.into()) });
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
            s = self.came.wait_timeout(s, wait).unwrap_or_else(PoisonError::into_inner).0;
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
            s.answers.push(Msg::Said { id, error });
        }
    }

    /// The answers to send now.
    pub fn answers(&self) -> Vec<Msg> {
        std::mem::take(&mut self.state().answers)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_at_a_time() {
        let h = Heard::new(true);
        let say = |id| h.hear(id, Voice { volume: 70, pcm: vec![id as i16] });
        assert!(h.next(Duration::ZERO).is_none());
        say(1);
        assert_eq!(h.next(Duration::ZERO).unwrap().pcm, [1]);
        h.answer(None);
        say(2);
        let busy = Msg::Said { id: 2, error: Some(BUSY.into()) };
        assert_eq!(h.answers(), [Msg::Said { id: 1, error: None }, busy]);
        // the first is over
        assert!(h.next(Duration::ZERO).is_none());
        say(3);
        assert_eq!(h.next(Duration::ZERO).unwrap().pcm, [3]);
        h.answer(Some("no speaker".into()));
        // said once
        h.answer(None);
        assert_eq!(h.answers(), [Msg::Said { id: 3, error: Some("no speaker".into()) }]);
    }
}
