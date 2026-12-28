//! Hands the encoder's output to the recording.

use crate::actions::filming::state::Filming;
use crate::adapters::js;
use leptos::prelude::*;
use media::{Codec, Track};
use wasm_bindgen::prelude::*;
use web_sys::{EncodedVideoChunk, EncodedVideoChunkType};

impl Filming {
    /// An encoded frame.
    #[allow(
        clippy::needless_pass_by_value,
        reason = "the encoder's callback hands the chunk over"
    )]
    pub(crate) fn chunk(&mut self, chunk: EncodedVideoChunk, meta: JsValue) {
        let mut data = vec![0u8; chunk.byte_length() as usize];
        if chunk.copy_to_with_u8_slice(&mut data).is_err() {
            return;
        }
        let config = js::get(&meta, "decoderConfig");
        if !config.is_undefined() {
            self.new_track(&config);
        }
        let key = chunk.type_() == EncodedVideoChunkType::Key;
        self.rec.sample(chunk.timestamp() as i64, data, key);
    }

    pub(crate) fn new_track(&mut self, config: &JsValue) {
        let Some(e) = &self.enc else { return };
        let desc = js::get(config, "description");
        let desc = (!desc.is_undefined()).then(|| js::bytes(&desc));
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
