//! Feeds the player the pieces around where a recording plays.

use crate::adapters::clock;
use crate::adapters::player::open::Player;
use crate::adapters::store::client::Client;
use crate::models::video_problem::VideoProblem;
use crate::pages::camera_view::state::V;
use crate::services::parts::Parts;
use domain::Piece;
use leptos::prelude::*;
use std::rc::Rc;

impl V {
    /// A piece of the video on the stage, kept for saving it.
    pub(crate) fn keep_piece(self, mine: u32, hash: &str, b: &[u8]) {
        if self.playback.epoch.try_get_value() == Some(mine) {
            self.playback
                .here
                .try_update_value(|h| h.insert(hash.to_string(), Rc::from(b)));
        }
    }

    /// Fetch what plays next, as long as this video is on the stage.
    pub(crate) async fn feed(
        self,
        c: &Client,
        pl: &Player,
        chunks: &[Piece],
        mut parts: Parts,
        mine: u32,
    ) -> Result<(), VideoProblem> {
        let current = move || self.playback.epoch.try_get_value() == Some(mine);
        while current() {
            let now = pl.now();
            if let Some(i) = parts.next(now, |t| pl.has(t)) {
                let b = c.fetch(&chunks[i].hash).await?;
                self.keep_piece(mine, &chunks[i].hash, &b);
                if current() {
                    parts.put(pl, &b).await?;
                }
                continue;
            }
            // nothing more to fetch for here: over a hole in the recording, if it's in one
            // (it stops a hair before what it has ends)
            if !pl.has(now + 0.15)
                && now + 0.5 < parts.secs()
                && let Some(t) = pl.next_after(now)
            {
                pl.go(t);
            }
            if parts.end_is_here(|t| pl.has(t)) && !pl.finished() {
                pl.finish();
            }
            clock::sleep(150).await;
        }
        Ok(())
    }
}
