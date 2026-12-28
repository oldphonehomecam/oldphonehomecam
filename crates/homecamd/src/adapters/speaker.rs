//! Plays what the owner says on this computer's speaker, through whichever player it has.

use protocol::Reason;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use recorder::{Camera, Voice};

use crate::config::camera::encoder_and_speaker::silent;

/// `PipeWire`'s and `PulseAudio`'s, then ALSA's own.
pub(crate) const PLAYERS: [(&str, &[&str]); 2] = [
    (
        "paplay",
        &[
            "--raw",
            "--format=s16le",
            "--rate=16000",
            "--channels=1",
            "--client-name=Old Phone Home Cam",
        ],
    ),
    (
        "aplay",
        &["-q", "-t", "raw", "-f", "S16_LE", "-r", "16000", "-c", "1", "-"],
    ),
];

/// A player this computer has.
pub struct Speaker(&'static str, &'static [&'static str]);

/// `SPEAKER=off` in the camera's settings file keeps it silent.
pub fn find() -> Option<Speaker> {
    if silent() {
        return None;
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    PLAYERS
        .iter()
        .find(|(name, _)| std::env::split_paths(&path).any(|d| d.join(name).is_file()))
        .map(|&(name, args)| Speaker(name, args))
}

impl Speaker {
    /// Play what comes until `stop`.
    pub fn run(&self, camera: &Camera, stop: &AtomicBool) {
        while !stop.load(Ordering::Relaxed) {
            if let Some(v) = camera.voice() {
                if let Err(e) = self.play(camera, &v) {
                    eprintln!("homecamd camera: {}: {e}", self.0);
                    camera.voiced(Some(Reason::SpeakerFailed));
                }
            }
        }
    }

    pub(crate) fn play(&self, camera: &Camera, v: &Voice) -> Result<(), String> {
        let mut child = Command::new(self.0)
            .args(self.1)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let mut to = child.stdin.take().ok_or("no input")?;
        let bytes: Vec<u8> = protocol::voice::at_volume(&v.pcm, v.volume)
            .into_iter()
            .flat_map(i16::to_le_bytes)
            .collect();
        // it takes the sound as fast as it plays it
        let feed = thread::spawn(move || to.write_all(&bytes).is_ok());
        // without a speaker it ends at once
        thread::sleep(Duration::from_millis(300));
        if let Ok(Some(s)) = child.try_wait() {
            if !s.success() {
                let _ = feed.join();
                return Err(s.to_string());
            }
        }
        camera.voiced(None);
        let _ = feed.join();
        let s = child.wait().map_err(|e| e.to_string())?;
        if s.success() {
            Ok(())
        } else {
            Err(s.to_string())
        }
    }
}
