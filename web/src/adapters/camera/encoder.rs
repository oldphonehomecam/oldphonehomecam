//! The browser's video encoder (`WebCodecs`), and what it makes.

use crate::adapters::camera::frame::Frame;
use crate::adapters::codecs::EncoderConfig;
use crate::adapters::js;
use crate::adapters::js::failure;
use crate::models::failure::Failure;
use crate::models::res::Res;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{EncodedVideoChunk, EncodedVideoChunkType, VideoEncoder, VideoFrame};

/// A video encoder, and what hears it.
pub(crate) struct Encoder {
    encoder: VideoEncoder,
    _callbacks: (Closure<dyn FnMut(JsValue, JsValue)>, js::Handler),
}

impl Encoder {
    /// Start one for `config`: `on_chunk` gets what it makes, `on_error` why it can't go on.
    pub(crate) fn start(
        config: &EncoderConfig,
        mut on_chunk: impl FnMut(Chunk) + 'static,
        mut on_error: impl FnMut(Failure) + 'static,
    ) -> Res<Self> {
        let on_out = Closure::<dyn FnMut(JsValue, JsValue)>::new(move |chunk: JsValue, meta: JsValue| {
            on_chunk(Chunk {
                chunk: chunk.unchecked_into(),
                meta,
            });
        });
        let on_err = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| on_error(failure(e)));
        let init = web_sys::VideoEncoderInit::new(on_err.as_ref().unchecked_ref(), on_out.as_ref().unchecked_ref());
        let encoder = VideoEncoder::new(&init).map_err(failure)?;
        encoder.configure(&config.0).map_err(failure)?;
        Ok(Self {
            encoder,
            _callbacks: (on_out, on_err),
        })
    }

    /// It is set up and has at most `queued` frames waiting.
    pub(crate) fn takes(&self, queued: u32) -> bool {
        self.encoder.state() == web_sys::CodecState::Configured && self.encoder.encode_queue_size() <= queued
    }

    /// Encode a copy of `frame` at `t_us`, a key frame or not; whether it took it.
    pub(crate) fn encode(&self, frame: &Frame, t_us: i64, key: bool) -> bool {
        let init = web_sys::VideoFrameInit::new();
        // web-sys declares this an i32 (35 minutes of microseconds); it is a 64-bit number
        js::set(&init, "timestamp", t_us as f64);
        let Ok(copy) = VideoFrame::new_with_video_frame_and_video_frame_init(&frame.0, &init) else {
            return false;
        };
        let o = web_sys::VideoEncoderEncodeOptions::new();
        o.set_key_frame(key);
        let took = self.encoder.encode_with_options(&copy, &o).is_ok();
        copy.close();
        took
    }

    pub(crate) fn close(&self) {
        let _ = self.encoder.close();
    }
}

/// An encoded frame, and what the encoder said with it.
pub(crate) struct Chunk {
    chunk: EncodedVideoChunk,
    meta: JsValue,
}

impl Chunk {
    /// Its bytes; none if they can't be read.
    pub(crate) fn bytes(&self) -> Option<Vec<u8>> {
        let mut data = vec![0u8; self.chunk.byte_length() as usize];
        self.chunk.copy_to_with_u8_slice(&mut data).ok()?;
        Some(data)
    }

    /// How to decode what follows, when it changed.
    pub(crate) fn decoder_config(&self) -> Option<DecoderConfig> {
        let config = js::get(&self.meta, "decoderConfig");
        (!config.is_undefined()).then_some(DecoderConfig(config))
    }

    pub(crate) fn is_key(&self) -> bool {
        self.chunk.type_() == EncodedVideoChunkType::Key
    }

    pub(crate) fn timestamp(&self) -> i64 {
        self.chunk.timestamp() as i64
    }
}

/// How to decode the video, as the encoder says.
pub(crate) struct DecoderConfig(JsValue);

impl DecoderConfig {
    /// Its codec's own description (H.264's avcC, AV1's av1C), if it has one.
    pub(crate) fn description(&self) -> Option<Vec<u8>> {
        let desc = js::get(&self.0, "description");
        (!desc.is_undefined()).then(|| js::bytes(&desc))
    }
}
