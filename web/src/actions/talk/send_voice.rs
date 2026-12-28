//! Sends what was said, and says how it went.

use crate::actions::talk::play_on::play_on;
use crate::actions::talk::talking::{TalkNow, Talking};
use crate::actions::wording::reasons::reason;
use crate::adapters::clock::sleep;
use crate::adapters::microphone::Mic;
use crate::locales::{fill, w};
use crate::models::res::Res;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::voice::RATE;

/// Less than this is nobody speaking.
pub(crate) const LEAST_S: f64 = 0.4;

impl Talking {
    pub(crate) fn send(self) {
        let Some(mic) = self.mic.try_update_value(Option::take).flatten() else {
            return;
        };
        self.held.set(false);
        self.now.set(TalkNow::Sending);
        spawn_local(async move {
            let r = self.sent(mic).await;
            let name = self.name.try_get_untracked().unwrap_or_default();
            match r {
                Ok(secs) => {
                    self.now.try_set(TalkNow::Playing);
                    self.tell(fill(w().talk.is_playing_it, &[("name", &name)]), false);
                    sleep((secs * 1000.0) as i32).await;
                    let done = fill(w().talk.played_on, &[("name", &name)]);
                    self.line.try_set(Some((done.clone(), false)));
                    self.now.try_set(TalkNow::Idle);
                    sleep(4_000).await;
                    if self
                        .line
                        .try_with_untracked(|l| l.as_ref().is_some_and(|l| l.0 == done))
                        == Some(true)
                    {
                        self.line.set(None);
                    }
                }
                Err(e) => {
                    self.now.try_set(TalkNow::Idle);
                    self.tell(e, true);
                }
            }
        });
    }

    /// What was said is on its way, and starts to play; how long it is, seconds.
    pub(crate) async fn sent(self, mic: Mic) -> Res<f64> {
        let pcm = mic
            .finish()
            .await
            .map_err(|e| fill(w().talk.couldnt_record_it_try_again, &[("value", &reason(&e))]))?;
        let secs = pcm.len() as f64 / f64::from(RATE);
        if secs < LEAST_S {
            return Err(w().talk.that_was_too_short_hold.into());
        }
        let c = self
            .ctx
            .client
            .try_get_untracked()
            .flatten()
            .ok_or_else(|| w().talk.not_connected_try_again_when)?;
        let (Some(home_id), Some(id)) = (self.home_id.try_get_value(), self.id.try_get_value()) else {
            return Err(String::new());
        };
        play_on(&c, home_id, id, &pcm, None)
            .await
            .map_err(|e| fill(w().talk.it_wasnt_played, &[("e", &e)]))?;
        Ok(secs)
    }
}
