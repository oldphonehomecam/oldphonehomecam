//! This camera's speaker: plays the owner's voice (`protocol::voice`); nothing of it is kept.

use crate::adapters::clock::sleep;
use crate::adapters::js;
use crate::models::sound::SpeakError;
use futures::future::select;
use protocol::voice::RATE;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::{AudioContext, AudioContextState};

/// This camera's speaker.
pub struct Speaker {
    pub(crate) ctx: AudioContext,
    /// when what plays now ends, on the context's clock
    pub(crate) until: Cell<f64>,
}

impl Speaker {
    /// Made when a person starts the camera: browsers play sound only on a page someone touched.
    pub fn new() -> Option<Rc<Self>> {
        let ctx = AudioContext::new().ok()?;
        // asleep until there is something to play
        let _ = ctx.suspend();
        Some(Rc::new(Self {
            ctx,
            until: Cell::new(0.0),
        }))
    }

    /// Start playing it, or say why not.
    pub async fn play(self: &Rc<Self>, pcm: &[i16], volume: u8) -> Result<(), SpeakError> {
        if self.until.get() > self.ctx.current_time() {
            return Err(SpeakError::Busy);
        }
        if let Ok(p) = self.ctx.resume() {
            // it never settles on a page nobody touched
            select(Box::pin(js::wait_any(p)), Box::pin(sleep(1_000))).await;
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

    pub(crate) fn start(&self, pcm: &[i16], volume: u8) -> Result<f64, JsValue> {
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
