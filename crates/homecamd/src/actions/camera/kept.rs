//! A camera on the network, recorded with the least work: its video is kept as the camera made it,
//! never opened, and movement is looked for in its small second stream. A picture is made only when the
//! recording asks for one, out of the last frames of the kept video.
//!
//! Not every camera's video can be kept: some make a kind browsers don't play everywhere (H.265), or
//! pieces too long to start watching from. Then [`Own::unfit`] says so, and it's made again (`Run`).

use std::path::Path;
use std::process::Child;
use std::sync::{Arc, Mutex};
use std::thread;

use recorder::Camera;

use crate::actions::camera::open_stream::open_both;
use crate::actions::camera::read_kept::{read_own, read_small};
use crate::actions::camera::seen::Seen;
use crate::adapters::ffmpeg::last_picture::Latest;
use crate::adapters::ffmpeg::pipe::Pipe;
use crate::adapters::programs::end;
use crate::models::rtsp::source::Source;

pub struct Own {
    pub(crate) video: Child,
    pub(crate) looker: Option<Child>,
    pub(crate) pipe: Option<Arc<Pipe>>,
    pub(crate) readers: Vec<thread::JoinHandle<()>>,
    pub(crate) unfit: Arc<Mutex<Option<&'static str>>>,
}

impl Own {
    /// `now`: the recording's clock, µs.
    pub(crate) fn start(
        ffmpeg: &str,
        dir: &Path,
        source: &Source,
        camera: &Arc<Camera>,
        seen: &Arc<Seen>,
        now: impl Fn() -> i64 + Clone + Send + 'static,
    ) -> Result<Self, String> {
        let mut readers = vec![];
        let (mut video, mut looker, pipe) = open_both(ffmpeg, dir, source, seen, &mut readers)?;
        let unfit = Arc::new(Mutex::new(None));
        let latest = Arc::new(Mutex::new(Latest::default()));

        let mut from = video.stdout.take().ok_or("no ffmpeg output")?;
        let (c, no, keep, clock, s, size) = (
            camera.clone(),
            unfit.clone(),
            latest.clone(),
            now.clone(),
            seen.clone(),
            source.size,
        );
        readers.push(thread::spawn(move || {
            read_own(&mut from, &c, &s, &no, &keep, size, clock);
        }));

        let (c, s, ffmpeg) = (camera.clone(), seen.clone(), ffmpeg.to_string());
        if let Some(l) = looker.as_mut() {
            let from = l.stdout.take().ok_or("no ffmpeg output")?;
            readers.push(thread::spawn(move || read_small(from, &c, &s, &latest, &ffmpeg, now)));
        } else if let Some(p) = pipe.clone() {
            readers.push(thread::spawn(move || {
                if let Ok(from) = p.read() {
                    read_small(from, &c, &s, &latest, &ffmpeg, now);
                }
            }));
        }
        Ok(Self {
            video,
            looker,
            pipe,
            readers,
            unfit,
        })
    }

    /// Why this camera's video can't be kept as it is, once that's clear.
    pub fn unfit(&self) -> Option<&'static str> {
        *self.unfit.lock().expect("unfit lock")
    }

    pub fn ended(&mut self) -> bool {
        !matches!(self.video.try_wait(), Ok(None))
            || self.looker.as_mut().is_some_and(|c| !matches!(c.try_wait(), Ok(None)))
    }

    pub fn stop(mut self) {
        end(&mut self.video);
        if let Some(l) = &mut self.looker {
            end(l);
        }
        if let Some(p) = &self.pipe {
            p.let_go();
        }
        for r in self.readers.drain(..) {
            let _ = r.join();
        }
    }
}
