//! The first word to the home computer: which camera this is.

use std::sync::atomic::Ordering;

use protocol::{Msg, Role};
use tungstenite::WebSocket;

use crate::actions::link::connection::send;
use crate::actions::shared::Shared;
use crate::adapters::socket::stream::Stream;

pub(super) fn hello(sh: &Shared, ws: &mut WebSocket<Stream>, camera: String, home_id: &str) -> Result<(), String> {
    let fresh = sh.fresh.swap(false, Ordering::Relaxed);
    send(
        ws,
        &Msg::Hello {
            role: Role::Camera,
            version: protocol::VERSION,
            home_id: home_id.into(),
            camera: Some(camera),
            name: Some(sh.name.clone()),
            codecs: vec!["avc1".into()],
            key: Some(sh.key.public.clone()),
            fresh,
            talks: sh.voice.talks,
        },
    )
}
