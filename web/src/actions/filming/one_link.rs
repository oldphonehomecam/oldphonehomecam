//! One link to the home computer: the hello, then what the link brings until it ends.

use crate::actions::filming::send_pieces::offer;
use crate::actions::filming::uploader::Uploader;
use crate::adapters::clock::{mono, sleep};
use crate::adapters::codecs::encodable;
use crate::adapters::link::{In, Incoming, Link};
use crate::adapters::outbox::waiting::Entry;
use crate::adapters::video_element::video_size;
use futures::future::{Either, select};
use protocol::{Msg, Role};
use recorder::Upload;
use std::rc::Rc;

impl Uploader {
    pub(crate) async fn hello(&self, link: &Link, fresh: bool) {
        let codecs = encodable(video_size(&self.video)).await;
        let _ = link.send(&Msg::Hello {
            role: Role::Camera,
            version: protocol::VERSION,
            home_id: self.home_id.clone(),
            camera: Some(self.camera.clone()),
            name: Some(self.name.clone()),
            codecs,
            key: Some(self.key.public.clone()),
            fresh,
            talks: self.speaker.is_some(),
        });
    }

    /// What this link brings, until it ends or the camera stops.
    pub(crate) async fn exchange(&mut self, link: &Rc<Link>, inc: &mut Incoming) {
        let mut up = Upload::<Entry>::new(mono());
        while !self.stopped() {
            if up.due(mono()) {
                offer(&self.outbox, link, &mut up, self.status).await;
            }
            let m = match select(Box::pin(inc.recv()), Box::pin(sleep(1000))).await {
                Either::Left((m, _)) => m,
                Either::Right(_) => continue,
            };
            let m = match m {
                In::Text(m) => m,
                In::Closed => break,
                In::Bin(_) => continue,
            };
            let step = up.on_message(m, mono());
            if !self.take(link, &mut up, step).await {
                break;
            }
        }
    }
}
