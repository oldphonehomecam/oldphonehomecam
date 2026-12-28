//! A video made by ffmpeg, running.

use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

use recorder::Camera;

use crate::actions::camera::listen::listen;
use crate::actions::camera::read_made::{read_gray, read_video};
use crate::actions::camera::seen::Seen;
use crate::adapters::ffmpeg::encoder::Encoder;
use crate::adapters::ffmpeg::last_picture::Latest;
use crate::adapters::ffmpeg::pi_camera::{pi_camera, plain_frames};
use crate::adapters::ffmpeg::pipe::Pipe;
use crate::adapters::programs::end;
use crate::config::camera::settings::{Config, Input};
use crate::models::picture_size::{bitrate, out_size};
use crate::models::rtsp::address;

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
        let rate = bitrate(h).to_string();
        let filter = format!("[0:v]split=2[v][p];[v]fps={fps},scale={w}:{h},{}[vo];[p]fps=2,scale={}:{}:flags=fast_bilinear,format=gray[po]", enc.upload, detect::W, detect::H);
        let (mut feeder, stdin, input) = match &c.input {
            Input::Ffmpeg(args) => (None, Stdio::null(), args.clone()),
            Input::Wifi(_) => (
                None,
                Stdio::piped(),
                address::args(true).into_iter().map(String::from).collect(),
            ),
            Input::PiCamera => {
                let mut f = Command::new("rpicam-vid")
                    .args(pi_camera(c.size, fps))
                    .env("LIBCAMERA_LOG_LEVELS", "*:WARN")
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .spawn()
                    .map_err(|e| format!("cannot start rpicam-vid: {e}"))?;
                let frames = f.stdout.take().ok_or("no rpicam-vid output")?;
                (Some(f), frames.into(), plain_frames(c.size, fps))
            }
        };
        // few threads: ffmpeg takes one per core and keeps pictures for each, 500 MB on a big computer
        // where ~130 do the same work
        let child = Command::new(&c.ffmpeg)
            .args([
                "-hide_banner",
                "-loglevel",
                "warning",
                "-nostdin",
                "-filter_threads",
                "1",
                "-filter_complex_threads",
                "1",
            ])
            .args(&enc.hw)
            .args(["-threads", "1"])
            .args(&input)
            .args(["-filter_complex", &filter])
            .args(["-map", "[vo]"])
            .args(&enc.args)
            .args([
                "-b:v",
                &rate,
                "-maxrate",
                &rate,
                "-g",
                &(fps * 2).to_string(),
                "-bf",
                "0",
            ])
            .args(["-bsf:v", "h264_metadata=aud=insert", "-f", "h264", "pipe:1"])
            .args(["-map", "[po]", "-threads", "1", "-f", "rawvideo", "-y"])
            .arg(pipe.name())
            .stdin(stdin)
            .stdout(Stdio::piped())
            .stderr(if matches!(c.input, Input::Wifi(_)) {
                Stdio::piped()
            } else {
                Stdio::inherit()
            })
            .spawn();
        let mut child = match child {
            Ok(child) => child,
            Err(e) => {
                feeder.iter_mut().for_each(end);
                return Err(format!("cannot start {}: {e}", c.ffmpeg));
            }
        };
        let mut readers = vec![];
        if let Input::Wifi(source) = &c.input {
            let list = address::list(&source.view, &source.login)?;
            // closed once written: ffmpeg then knows it's the whole list
            child
                .stdin
                .take()
                .ok_or("no ffmpeg input")?
                .write_all(list.as_bytes())
                .map_err(|e| format!("ffmpeg: {e}"))?;
            let said = child.stderr.take().ok_or("no ffmpeg messages")?;
            readers.push(listen(said, &source.login, seen));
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
