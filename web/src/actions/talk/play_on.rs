//! Plays a sound on a camera.

use crate::actions::wording::reasons::reason;
use crate::adapters::clock::sleep;
use crate::adapters::store::client::Client;
use crate::locales::w;
use crate::models::res::Res;
use protocol::Action;

/// Play `pcm` on a camera; done once it starts to.
pub(crate) async fn play_on(c: &Client, home_id: String, camera: String, pcm: &[i16], volume: Option<u8>) -> Res<()> {
    let sent = c.act(Action::Say {
        home_id,
        camera,
        sound: protocol::voice::encode(pcm),
        volume,
    });
    match futures::future::select(Box::pin(sent), Box::pin(sleep(40_000))).await {
        futures::future::Either::Left((r, _)) => r.map_err(|e| reason(&e)),
        futures::future::Either::Right(_) => Err(w().talk.no_answer_came.into()),
    }
}
