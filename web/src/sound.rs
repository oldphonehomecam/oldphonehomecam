//! The owner's voice: recorded here with the microphone, and played here when this browser is a
//! camera. In between it's a message (`protocol::voice`); nothing of it is kept.

use std::cell::Cell;
use std::rc::Rc;

use futures::channel::oneshot;
use futures::future::select;
use protocol::voice::{BUSY, MAX_S, RATE};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{AudioBuffer, AudioContext, AudioContextState, BlobEvent, MediaRecorder, MediaStream, MediaStreamConstraints, MediaStreamTrack, OfflineAudioContext};

use crate::util::{self, Res, msg, sleep, wait};

/// This camera's speaker.
pub struct Speaker {
    ctx: AudioContext,
    /// when what plays now ends, on the context's clock
    until: Cell<f64>,
}

impl Speaker {
    /// Made when a person starts the camera: browsers play sound only on a page someone touched.
    pub fn new() -> Option<Rc<Self>> {
        let ctx = AudioContext::new().ok()?;
        // asleep until there is something to play
        let _ = ctx.suspend();
        Some(Rc::new(Self { ctx, until: Cell::new(0.0) }))
    }

    /// Start playing it, or say why not.
    pub async fn play(self: &Rc<Self>, pcm: &[i16], volume: u8) -> Result<(), SpeakError> {
        if self.until.get() > self.ctx.current_time() {
            return Err(SpeakError::Busy);
        }
        if let Ok(p) = self.ctx.resume() {
            // it never settles on a page nobody touched
            select(Box::pin(util::wait_any(p)), Box::pin(sleep(1_000))).await;
        }
        if self.ctx.state() != AudioContextState::Running {
            return Err(SpeakError::NeedsTap);
        }
        let secs = self.start(pcm, volume).map_err(|e| {
            web_sys::console::warn_1(&e);
            SpeakError::Browser
        })?;
        let until = self.ctx.current_time() + secs;
        self.until.set(until);
        let me = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            sleep((secs * 1000.0) as i32 + 500).await;
            // nothing newer plays
            if me.until.get() <= until {
                let _ = me.ctx.suspend();
            }
        });
        Ok(())
    }

    fn start(&self, pcm: &[i16], volume: u8) -> Result<f64, JsValue> {
        let buf = self.ctx.create_buffer(1, pcm.len() as u32, RATE as f32)?;
        let wave: Vec<f32> = pcm.iter().map(|&s| f32::from(s) / 32_768.0).collect();
        buf.copy_to_channel(&wave, 0)?;
        let (src, gain) = (self.ctx.create_buffer_source()?, self.ctx.create_gain()?);
        src.set_buffer(Some(&buf));
        gain.gain().set_value(f32::from(volume.min(100)) / 100.0);
        src.connect_with_audio_node(&gain)?;
        gain.connect_with_audio_node(&self.ctx.destination())?;
        src.start()?;
        Ok(buf.duration())
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        let _ = self.ctx.close();
    }
}

/// Why the microphone can't be used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NoMic {
    Blocked,
    Missing,
    /// the page isn't on HTTPS, so browsers don't offer it
    Insecure,
    Failed,
}

/// The microphone, recording from [`Mic::open`] on; dropping it lets go of it.
pub struct Mic {
    stream: MediaStream,
    recorder: MediaRecorder,
    parts: js_sys::Array,
    stopped: Option<oneshot::Receiver<()>>,
    _on_part: Closure<dyn FnMut(BlobEvent)>,
    _on_stop: Closure<dyn FnMut()>,
}

impl Mic {
    pub async fn open() -> Result<Self, NoMic> {
        let nav = util::window().navigator();
        if util::get(&nav, "mediaDevices").is_undefined() {
            return Err(NoMic::Insecure);
        }
        let c = MediaStreamConstraints::new();
        let audio = js_sys::Object::new();
        // the live video has no sound, so there is no echo to take out of the voice
        util::set(&audio, "echoCancellation", false);
        util::set(&audio, "noiseSuppression", true);
        util::set(&audio, "autoGainControl", true);
        c.set_audio(&audio);
        let asked = nav.media_devices().and_then(|m| m.get_user_media_with_constraints(&c)).map_err(|_| NoMic::Failed)?;
        let stream: MediaStream = match JsFuture::from(asked).await {
            Ok(s) => s.unchecked_into(),
            Err(e) => {
                return Err(match util::get(&e, "name").as_string().as_deref() {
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

    fn record(stream: MediaStream) -> Result<Self, JsValue> {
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
        Ok(Self { stream, recorder, parts, stopped: Some(stopped), _on_part: on_part, _on_stop: on_stop })
    }

    /// Stop recording: what was said, as loud as it can be without distortion.
    pub async fn finish(mut self) -> Res<Vec<i16>> {
        self.recorder.stop().map_err(msg)?;
        if let Some(s) = self.stopped.take() {
            select(s, Box::pin(sleep(3_000))).await;
        }
        hang_up(&self.stream);
        let blob = web_sys::Blob::new_with_blob_sequence(&self.parts).map_err(msg)?;
        let bytes = wait::<js_sys::ArrayBuffer>(blob.array_buffer()).await?;
        // decoding in a context of this rate also brings the sound to it
        let ctx = OfflineAudioContext::new_with_number_of_channels_and_length_and_sample_rate(1, 1, RATE as f32).map_err(msg)?;
        let sound = wait::<AudioBuffer>(ctx.decode_audio_data(&bytes).map_err(msg)?).await?;
        Ok(samples(&sound.get_channel_data(0).map_err(msg)?))
    }
}

impl Drop for Mic {
    fn drop(&mut self) {
        self.recorder.set_ondataavailable(None);
        self.recorder.set_onstop(None);
        hang_up(&self.stream);
    }
}

fn hang_up(stream: &MediaStream) {
    for t in stream.get_tracks() {
        t.unchecked_into::<MediaStreamTrack>().stop();
    }
}

/// Old phones are quiet: a soft voice is raised, up to four times (more would raise the noise).
fn samples(wave: &[f32]) -> Vec<i16> {
    let peak = wave.iter().fold(0f32, |m, s| m.max(s.abs()));
    let gain = (0.9 / peak.max(0.001)).min(4.0) * 32_767.0;
    wave.iter().take((RATE * MAX_S) as usize).map(|s| (s * gain) as i16).collect()
}

/// Three rising notes, to try a camera's speaker.
pub fn chime() -> Vec<i16> {
    let note = RATE as usize / 4;
    let one = |hz: f32| {
        (0..note).map(move |i| {
            let t = i as f32 / RATE as f32;
            // in quickly, out slowly: no clicks
            let level = (t / 0.01).min(1.0) * (1.0 - i as f32 / note as f32);
            ((t * hz * std::f32::consts::TAU).sin() * level * 24_000.0) as i16
        })
    };
    [523.3, 659.3, 784.0].into_iter().flat_map(one).collect()
}

pub enum SpeakError {
    Busy,
    NeedsTap,
    Browser,
}

impl SpeakError {
    pub fn wire_text(self) -> String {
        use crate::locales::en::WORDS;
        match self {
            Self::Busy => BUSY,
            Self::NeedsTap => WORDS.talk.sound_its_page_needs_a_tap,
            Self::Browser => WORDS.talk.sound_its_browser_couldnt_play_it,
        }
        .into()
    }
}
