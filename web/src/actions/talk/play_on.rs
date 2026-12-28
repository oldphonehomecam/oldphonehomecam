//! Plays a sound on a camera.

use crate::adapters::clock::sleep;
use crate::adapters::store::client::Client;
use crate::models::failure::Failure;
use crate::models::res::Res;
use protocol::{Action, Reason};

/// Play `pcm` on a camera; done once it starts to.
pub(crate) async fn play_on(c: &Client, home_id: String, camera: String, pcm: &[i16], volume: Option<u8>) -> Res<()> {
    let sent = c.act(Action::Say {
        home_id,
        camera,
        sound: protocol::voice::encode(pcm),
        volume,
    });
    match futures::future::select(Box::pin(sent), Box::pin(sleep(40_000))).await {
        futures::future::Either::Left((r, _)) => r,
        futures::future::Either::Right(_) => Err(Failure::Refused(Reason::NoAnswer)),
    }
}
