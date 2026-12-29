//! A video made by ffmpeg, running.

use std::io::Write;
use std::process::Child;
use std::sync::{Arc, Mutex};
use std::thread;

use recorder::Camera;

use crate::actions::camera::listen::listen;
use crate::actions::camera::made_command::{feed, make};
use crate::actions::camera::read_made::{read_gray, read_video};
use crate::actions::camera::seen::Seen;
use crate::adapters::ffmpeg::encoder::Encoder;
use crate::adapters::ffmpeg::last_picture::Latest;
use crate::adapters::ffmpeg::pipe::Pipe;
use crate::adapters::programs::end;
use crate::config::camera::settings::{Config, Input};
use crate::models::picture_size::out_size;
use crate::models::rtsp::address;
use crate::models::rtsp::source::Source;

/// One ffmpeg run at a (height, fps).
pub(crate) struct Run {
    pub(crate) child: Child,
    /// `rpicam-vid`, with a Pi's own camera
    pub(crate) feeder: Option<Child>,
    pub(crate) readers: Vec<thread::JoinHandle<()>>,
    pub(crate) encode: (u32, u32),
    /// where the pictures come through
    pub(crate) pipe: Arc<Pipe>,
}

impl Run {
    pub(crate) fn start(
        c: &Config,
        enc: &Encoder,
        camera: &Arc<Camera>,
        seen: &Arc<Seen>,
        encode: (u32, u32),
        t0_us: i64,
    ) -> Result<Self, String> {
        let (max_h, fps) = (encode.0, encode.1.clamp(1, 30));
        let (w, h) = out_size(c.size, max_h);
        let pipe = Arc::new(Pipe::new(&c.dir).map_err(|e| format!("no way for the pictures: {e}"))?);
        let (mut feeder, stdin, input) = feed(c, fps)?;
        let child = make(c, enc, (stdin, &input), (w, h), fps, pipe.name()).spawn();
        let mut child = match child {
            Ok(child) => child,
            Err(e) => {
                feeder.iter_mut().for_each(end);
                return Err(format!("cannot start {}: {e}", c.ffmpeg));
            }
        };
        let mut readers = vec![];
        if let Input::Wifi(source) = &c.input {
            readers.push(give_addresses(&mut child, source, seen)?);
        }
        let latest = Arc::new(Mutex::new(Latest::default()));
        let mut video = child.stdout.take().ok_or("no ffmpeg output")?;
        let (v, keep) = (camera.clone(), latest.clone());
        readers.push(thread::spawn(move || {
            read_video(&mut video, &v, &keep, (w, h), fps, t0_us);
        }));
        let (p, sees, from, ffmpeg) = (camera.clone(), seen.clone(), pipe.clone(), c.ffmpeg.clone());
        readers.push(thread::spawn(move || {
            read_gray(&from, &p, &sees, &latest, &ffmpeg, t0_us);
        }));
        Ok(Self {
            child,
            feeder,
            readers,
            encode,
            pipe,
        })
    }

    pub(crate) fn stop(mut self) {
        end(&mut self.child);
        self.feeder.iter_mut().for_each(end);
        // one that failed before its first picture never opened the pipe, and its reader waits for that
        self.pipe.let_go();
        for r in self.readers.drain(..) {
            let _ = r.join();
        }
    }
}

/// Gives ffmpeg the addresses of a camera on the network, and listens to what it says of it.
fn give_addresses(child: &mut Child, source: &Source, seen: &Arc<Seen>) -> Result<thread::JoinHandle<()>, String> {
    let list = address::list(&source.view, &source.login)?;
    // closed once written: ffmpeg then knows it's the whole list
    child
        .stdin
        .take()
        .ok_or("no ffmpeg input")?
        .write_all(list.as_bytes())
        .map_err(|e| format!("ffmpeg: {e}"))?;
    let said = child.stderr.take().ok_or("no ffmpeg messages")?;
    Ok(listen(said, &source.login, seen))
}
