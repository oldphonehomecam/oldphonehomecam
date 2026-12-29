//! Asking for the microphone: what the browser is asked for, and why it may say no.

use crate::adapters::microphone::{Mic, hang_up};
use crate::adapters::{js, page};
use crate::models::sound::NoMic;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{MediaStream, MediaStreamConstraints};

impl Mic {
    /// Ask for the microphone, and start recording.
    pub async fn open() -> Result<Self, NoMic> {
        let nav = page::window().navigator();
        if js::get(&nav, "mediaDevices").is_undefined() {
            return Err(NoMic::Insecure);
        }
        let asked = nav
            .media_devices()
            .and_then(|m| m.get_user_media_with_constraints(&voice()))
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
}

/// What is asked of the microphone: a voice, clear and even.
fn voice() -> MediaStreamConstraints {
    let c = MediaStreamConstraints::new();
    let audio = js_sys::Object::new();
    // the live video has no sound, so there is no echo to take out of the voice
    js::set(&audio, "echoCancellation", false);
    js::set(&audio, "noiseSuppression", true);
    js::set(&audio, "autoGainControl", true);
    c.set_audio(&audio);
    c
}
