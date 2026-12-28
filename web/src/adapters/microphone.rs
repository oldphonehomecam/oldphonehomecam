//! The microphone: records the owner's voice (`protocol::voice`); nothing of it is kept.

use crate::adapters::clock::sleep;
use crate::adapters::js::{failure, wait};
use crate::adapters::voice_samples::samples;
use crate::adapters::{js, page};
use crate::models::res::Res;
use crate::models::sound::NoMic;
use futures::channel::oneshot;
use futures::future::select;
use protocol::voice::RATE;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    AudioBuffer, BlobEvent, MediaRecorder, MediaStream, MediaStreamConstraints, MediaStreamTrack, OfflineAudioContext,
};

/// The microphone, recording from [`Mic::open`] on; dropping it lets go of it.
pub struct Mic {
    pub(crate) stream: MediaStream,
    pub(crate) recorder: MediaRecorder,
    pub(crate) parts: js_sys::Array,
    pub(crate) stopped: Option<oneshot::Receiver<()>>,
    pub(crate) _on_part: Closure<dyn FnMut(BlobEvent)>,
    pub(crate) _on_stop: Closure<dyn FnMut()>,
}

impl Mic {
    pub async fn open() -> Result<Self, NoMic> {
        let nav = page::window().navigator();
        if js::get(&nav, "mediaDevices").is_undefined() {
            return Err(NoMic::Insecure);
        }
        let c = MediaStreamConstraints::new();
        let audio = js_sys::Object::new();
        // the live video has no sound, so there is no echo to take out of the voice
        js::set(&audio, "echoCancellation", false);
        js::set(&audio, "noiseSuppression", true);
        js::set(&audio, "autoGainControl", true);
        c.set_audio(&audio);
        let asked = nav
            .media_devices()
            .and_then(|m| m.get_user_media_with_constraints(&c))
            .map_err(|_| NoMic::Failed)?;
        let stream: MediaStream = match JsFuture::from(asked).await {
            Ok(s) => s.unchecked_into(),
            Err(e) => {
                return Err(match js::get(&e, "name").as_string().as_deref() {
                    Some("NotAllowedError" | "SecurityError") => NoMic::Blocked,
                    Some("NotFoundError") => NoMic::Missing,
                    _ => NoMic::Failed,
                });
            }
        };
        Self::record(stream.clone()).map_err(|_| {
            hang_up(&stream);
            NoMic::Failed
        })
    }

    pub(crate) fn record(stream: MediaStream) -> Result<Self, JsValue> {
        let recorder = MediaRecorder::new_with_media_stream(&stream)?;
        let parts = js_sys::Array::new();
        let p = parts.clone();
        let on_part = Closure::<dyn FnMut(BlobEvent)>::new(move |e: BlobEvent| {
            if let Some(b) = e.data() {
                p.push(&b);
            }
        });
        let (tx, stopped) = oneshot::channel();
        let mut tx = Some(tx);
        let on_stop = Closure::<dyn FnMut()>::new(move || {
            if let Some(tx) = tx.take() {
                let _ = tx.send(());
            }
        });
        recorder.set_ondataavailable(Some(on_part.as_ref().unchecked_ref()));
        recorder.set_onstop(Some(on_stop.as_ref().unchecked_ref()));
        recorder.start()?;
        Ok(Self {
            stream,
            recorder,
            parts,
            stopped: Some(stopped),
            _on_part: on_part,
            _on_stop: on_stop,
        })
    }

    /// Stop recording: what was said, as loud as it can be without distortion.
    pub async fn finish(mut self) -> Res<Vec<i16>> {
        self.recorder.stop().map_err(failure)?;
        if let Some(s) = self.stopped.take() {
            select(s, Box::pin(sleep(3_000))).await;
        }
        hang_up(&self.stream);
        let blob = web_sys::Blob::new_with_blob_sequence(&self.parts).map_err(failure)?;
        let bytes = wait::<js_sys::ArrayBuffer>(blob.array_buffer()).await?;
        // decoding in a context of this rate also brings the sound to it
        let ctx = OfflineAudioContext::new_with_number_of_channels_and_length_and_sample_rate(1, 1, RATE as f32)
            .map_err(failure)?;
        let sound = wait::<AudioBuffer>(ctx.decode_audio_data(&bytes).map_err(failure)?).await?;
        Ok(samples(&sound.get_channel_data(0).map_err(failure)?))
    }
}

impl Drop for Mic {
    fn drop(&mut self) {
        self.recorder.set_ondataavailable(None);
        self.recorder.set_onstop(None);
        hang_up(&self.stream);
    }
}

pub(crate) fn hang_up(stream: &MediaStream) {
    for t in stream.get_tracks() {
        t.unchecked_into::<MediaStreamTrack>().stop();
    }
}
