//! Plays a recording from its pieces.

use crate::adapters::player::open::{Player, mime_of};
use crate::adapters::store::client::Client;
use crate::models::failure::Failure;
use crate::models::res::Res;
use crate::models::stage::Mode;
use crate::models::video_problem::VideoProblem;
use crate::pages::camera_view::past_problem::past_error;
use crate::pages::camera_view::state::V;
use crate::services::parts::Parts;
use domain::{Piece, Recording};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Query;
use std::rc::Rc;

impl V {
    /// A recording's pieces, in order.
    pub(crate) async fn pieces(self, c: &Client, p: &Recording) -> Res<Vec<Piece>> {
        let home_id = self.home_id.try_get_value().ok_or(Failure::Unreachable)?;
        let mut v: Vec<Piece> = c
            .query(Query::RecordingPieces {
                home_id,
                camera: p.camera.clone(),
                recording: p.id.clone(),
            })
            .await?;
        v.sort_by_key(|x| x.seq);
        Ok(v)
    }

    /// Play a recording on the stage (`again`: even if it is the one already there).
    pub(crate) fn play(self, p: Recording, again: bool) {
        if !again
            && self
                .stage
                .mode
                .with_untracked(|m| matches!(m, Mode::Past(q) if q.id == p.id))
        {
            return;
        }
        // tried again (the connection came back): from where it was
        let from = if again && self.stage.frame.get_untracked() {
            self.stage.video.get_untracked().map_or(0.0, |v| v.current_time())
        } else {
            0.0
        };
        self.stop_live(false);
        let mine = self.reset(Mode::Past(p.clone()));
        let name = self.name.get_untracked();
        self.picture_of(&p);
        spawn_local(async move {
            let r = self.load_past(&p, mine, from).await;
            if self.playback.epoch.try_get_value() == Some(mine)
                && let Err(e) = r
            {
                let n = past_error(&e, &name);
                self.ctx.frame.say(n.title.clone(), true);
                self.stage.note.try_set(Some(n));
            }
        });
    }
    /// Play a recording from `from`: its first piece, then those around where it plays, wherever the
    /// person goes in it, until something else is on the stage.
    pub(crate) async fn load_past(self, p: &Recording, mine: u32, from: f64) -> Result<(), VideoProblem> {
        let (Some(c), Some(v)) = (
            self.ctx.client_soon().await,
            self.stage.video.try_get_untracked().flatten(),
        ) else {
            return Err(Failure::Unreachable.into());
        };
        let pieces = self.pieces(&c, p).await?;
        let (init, chunks) = pieces.split_first().ok_or(VideoProblem::Gone)?;
        let init = {
            let b = c.fetch(&init.hash).await?;
            self.keep_piece(mine, &init.hash, &b);
            b
        };
        let mime = mime_of(&init)
            .or_else(|| p.codec.as_ref().map(|c| format!("video/mp4; codecs=\"{c}\"")))
            .ok_or(VideoProblem::UnsupportedCodec)?;
        let first = c.fetch(&chunks.first().ok_or(VideoProblem::Gone)?.hash).await?;
        if self.playback.epoch.try_get_value() != Some(mine) {
            return Ok(());
        }
        self.keep_piece(mine, &chunks[0].hash, &first);
        let parts = Parts::new(chunks);
        if !p.open {
            self.stage.len.try_set(Some((parts.secs() as i64).max(1)));
        }
        let pl = Rc::new(Player::open(&v, &mime).await?);
        pl.append(&init).await?;
        self.playback.player.set_value(Some(pl.clone()));
        pl.start_at_zero(&init, &first);
        pl.append(&first).await?;
        pl.set_length(parts.secs()).await;
        pl.seek_start();
        if from > 0.0 {
            pl.go(from);
        }
        self.feed(&c, &pl, chunks, parts, mine).await
    }
}
