//! Hands the encoder's output to the recording.

use crate::actions::filming::state::Filming;
use crate::adapters::camera::encoder::{Chunk, DecoderConfig};
use leptos::prelude::*;
use media::{Codec, Track};

impl Filming {
    /// An encoded frame.
    #[allow(
        clippy::needless_pass_by_value,
        reason = "the encoder's callback hands the chunk over"
    )]
    pub(crate) fn chunk(&mut self, chunk: Chunk) {
        let Some(data) = chunk.bytes() else {
            return;
        };
        if let Some(config) = chunk.decoder_config() {
            self.new_track(&config);
        }
        let key = chunk.is_key();
        self.rec.sample(chunk.timestamp(), data, key);
    }

    pub(crate) fn new_track(&mut self, config: &DecoderConfig) {
        let Some(e) = &self.enc else { return };
        let desc = config.description();
        let codec = match e.codec.get(..4) {
            Some("avc1") => match desc {
                Some(avcc) => Codec::Avc { avcc },
                None => return,
            },
            Some("vp09") => Codec::Vp9 { codec: e.codec.clone() },
            _ => Codec::Av1 {
                codec: e.codec.clone(),
                av1c: desc,
            },
        };
        self.rec.set_track(Track {
            codec,
            width: e.width as u16,
            height: e.height as u16,
        });
        self.status.video.set(self.rec.video.clone());
    }
}
