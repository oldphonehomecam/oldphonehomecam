//! Records the camera of this computer, or one on the network, for as long as the program runs.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use recorder::Camera;

use crate::actions::camera::keep_recording::Recording;
use crate::adapters::ffmpeg::encoder::encoder;
use crate::adapters::speaker;
use crate::config::camera::settings::Config;

pub(crate) fn status(camera: &Camera) -> serde_json::Value {
    serde_json::from_str(&camera.status()).unwrap_or_default()
}

pub(crate) fn encode_of(s: &serde_json::Value) -> Option<(u32, u32)> {
    Some((s["encode"][0].as_u64()? as u32, s["encode"][1].as_u64()? as u32))
}

/// Record until `stop` is set: the recording open then ends where its chunks do.
pub fn run(c: &Config, stop: &AtomicBool) -> Result<(), String> {
    std::fs::create_dir_all(&c.dir).map_err(|e| format!("{}: {e}", c.dir.display()))?;
    let recorder::Found {
        home_id, name: home, ..
    } = recorder::discover(&c.computer)?;
    eprintln!(
        "homecamd camera: {} for {home} ({home_id}); camera {}",
        c.name,
        recorder::camera_id(&c.dir)?
    );
    let speaker = speaker::find();
    let camera = Arc::new(Camera::start(
        &c.dir,
        &c.computer,
        &home_id,
        &c.name,
        speaker.is_some(),
    )?);
    let quiet = Arc::new(AtomicBool::new(false));
    let voice = speaker.map(|s| {
        let (camera, quiet) = (camera.clone(), quiet.clone());
        thread::spawn(move || s.run(&camera, &quiet))
    });
    let mut asked = None::<Instant>;
    let mut recording = Recording::new(c, camera.clone(), encoder(&c.ffmpeg));
    let mut said = String::new();
    while !stop.load(Ordering::Relaxed) {
        // in a home with several computers another one may take over: then it sends there
        if asked.is_none_or(|t| t.elapsed() > Duration::from_secs(60)) {
            asked = Some(Instant::now());
            if let Ok(others) = recorder::computers(&c.computer) {
                camera.set_computer(
                    &std::iter::once(c.computer.clone())
                        .chain(others)
                        .collect::<Vec<_>>()
                        .join(" "),
                );
            }
        }
        let s = status(&camera);
        let line = format!(
            "{} · {} recordings · waiting to send: {}",
            s["link"].as_str().unwrap_or(""),
            s["recordings"],
            s["outbox"][0]
        );
        if line != said {
            eprintln!("homecamd camera: {line}");
            said = line;
        }
        recording.look(
            encode_of(&s).unwrap_or((1080, 15)),
            s["recording"].as_bool().unwrap_or(false),
        );
        thread::sleep(Duration::from_millis(500));
    }
    recording.stop();
    drop(recording);
    quiet.store(true, Ordering::Relaxed);
    if let Some(v) = voice {
        let _ = v.join();
    }
    match Arc::try_unwrap(camera) {
        Ok(camera) => camera.stop(),
        Err(_) => return Err("the camera is still in use".into()),
    }
    Ok(())
}
