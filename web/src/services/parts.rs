//! Which piece of a recording to fetch next, and which to let go.

use domain::{Ms, Piece};

/// a recording is fetched this far ahead of where it plays, s (less where it doesn't fit)
pub(crate) const AHEAD: f64 = 60.0;

/// How a recording's piece is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Got {
    No,
    /// fetched, and not seen in the player yet (or never: it doesn't play)
    Sent,
    Here,
}

/// A recording's pieces on its own clock, from 0:00.
pub(crate) struct Parts {
    /// from, to, s
    pub(crate) at: Vec<(f64, f64)>,
    pub(crate) got: Vec<Got>,
    pub(crate) ahead: f64,
}

impl Parts {
    pub(crate) fn new(chunks: &[Piece]) -> Self {
        let zero = chunks.first().map_or(0, |c| c.t0);
        let secs = |t: Ms| (t - zero) as f64 / 1000.0;
        Self {
            at: chunks.iter().map(|c| (secs(c.t0), secs(c.t1))).collect(),
            got: (0..chunks.len())
                .map(|i| if i == 0 { Got::Sent } else { Got::No })
                .collect(),
            ahead: AHEAD,
        }
    }

    pub(crate) fn secs(&self) -> f64 {
        self.at.iter().map(|a| a.1).fold(1.0, f64::max)
    }

    /// The piece to fetch next, for a video at `now`: the one playing, then those up to `ahead`.
    pub(crate) fn next(&mut self, now: f64, has: impl Fn(f64) -> bool) -> Option<usize> {
        for (a, g) in self.at.iter().zip(&mut self.got) {
            // one the browser let go is fetched again once it's near
            *g = match (*g, has(f64::midpoint(a.0, a.1))) {
                (_, true) => Got::Here,
                (Got::Here, false) => Got::No,
                (g, false) => g,
            };
        }
        let here = self.at.iter().position(|a| now < a.1).unwrap_or(self.at.len() - 1);
        let i = (here..self.at.len())
            .take_while(|&i| i == here || self.at[i].0 < now + self.ahead)
            .find(|&i| self.got[i] == Got::No);
        // the pieces' times are the camera's clock, only close to the video's: when the piece
        // that should play now came and doesn't, it's in the one before
        let before = here
            .checked_sub(1)
            .filter(|&b| self.got[here] != Got::No && !has(now) && self.got[b] == Got::No);
        let i = before.or(i)?;
        self.got[i] = Got::Sent;
        Some(i)
    }

    /// Where the first piece past `ahead` starts: what stays is whole pieces.
    pub(crate) fn room_end(&self, now: f64) -> f64 {
        self.at
            .iter()
            .map(|a| a.0)
            .find(|&from| from >= now + self.ahead)
            .unwrap_or(f64::INFINITY)
    }

    /// Its last piece can play.
    pub(crate) fn end_is_here(&self, has: impl Fn(f64) -> bool) -> bool {
        self.at.last().is_none_or(|a| has(f64::midpoint(a.0, a.1)))
    }
}
