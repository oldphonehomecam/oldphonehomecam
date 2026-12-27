//! A camera on the network, recorded with the least work: its video is kept as the camera made it,
//! never opened, and movement is looked for in its small second stream. A picture is made only when the
//! recording asks for one, out of the last frames of the kept video.
//!
//! Not every camera's video can be kept: some make a kind browsers don't play everywhere (H.265), or
//! pieces too long to start watching from. Then [`Own::unfit`] says so, and it's made again (`Run`).

use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

use camcore::Camera;

use super::ts::{Reader, Video};
use super::{end, has_nal, listen, Seen};
use crate::common::rtsp::{self, Source};

/// A keyframe at least this often, µs: a video starts at one, and so does watching.
const LONGEST_GOP: i64 = 10_000_000;

/// The camera's clock put on ours. A camera's own times are even, where frames arrive in bursts; but
/// its clock runs at its own pace.
#[derive(Default)]
struct Clock {
    offset: Option<f64>,
    last: i64,
}

impl Clock {
    /// Our time of a frame the camera made at `theirs` and that came at `now` (µs).
    fn ours(&mut self, theirs: i64, now: i64) -> i64 {
        let seen = (now - theirs) as f64;
        let offset = match self.offset {
            // the camera started over, or set its clock
            Some(o) if (seen - o).abs() > 5e6 => seen,
            // one that came sooner than all before was held up less: the times lean on those
            Some(o) if seen < o => o + (seen - o) * 0.1,
            Some(o) => o + (seen - o) * 0.002,
            None => seen,
        };
        self.offset = Some(offset);
        self.last = (theirs + offset as i64).max(self.last + 1000);
        self.last
    }
}

/// The kept video since its last keyframe: enough to make a picture of now.
#[derive(Default, Clone)]
struct Latest {
    frames: u32,
    data: Vec<u8>,
}

pub struct Own {
    video: Child,
    looker: Child,
    readers: Vec<thread::JoinHandle<()>>,
    unfit: Arc<Mutex<Option<&'static str>>>,
}

/// ffmpeg on one of the camera's streams. What it says is passed on without the login.
fn open(ffmpeg: &str, source: &Source, view: &str, out: &[&str], seen: &Arc<Seen>, readers: &mut Vec<thread::JoinHandle<()>>) -> Result<Child, String> {
    let list = rtsp::list(view, &source.login)?;
    let mut child = Command::new(ffmpeg)
        .args(["-hide_banner", "-loglevel", "warning", "-nostdin", "-filter_threads", "1", "-threads", "1"])
        .args(rtsp::args(false))
        .args(out)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start {ffmpeg}: {e}"))?;
    // closed once written: ffmpeg then knows it's the whole list. One that is gone already says why itself
    if let Some(mut to) = child.stdin.take() {
        let _ = to.write_all(list.as_bytes());
    }
    if let Some(said) = child.stderr.take() {
        readers.push(listen(said, &source.login, seen));
    }
    Ok(child)
}

/// The last of these frames as a JPEG, at most 1920 wide.
fn picture(ffmpeg: &str, latest: Latest) -> Option<Vec<u8>> {
    let last = format!("select='eq(n,{})',scale='min(1920,iw)':-2:out_range=full,format=yuv420p", latest.frames.checked_sub(1)?);
    let mut child = Command::new(ffmpeg)
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-threads", "1", "-f", "h264", "-i", "pipe:0", "-vf", &last])
        .args(["-frames:v", "1", "-color_range", "pc", "-c:v", "mjpeg", "-q:v", "4", "-f", "mjpeg", "pipe:1"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut to = child.stdin.take()?;
    let mut out = child.stdout.take()?;
    // on its own: it takes them only as fast as it gives the picture
    let feed = thread::spawn(move || to.write_all(&latest.data).is_ok());
    let mut jpeg = vec![];
    let read = out.read_to_end(&mut jpeg);
    let _ = child.wait();
    let _ = feed.join();
    (read.is_ok() && !jpeg.is_empty()).then_some(jpeg)
}

impl Own {
    /// `now`: the recording's clock, µs.
    pub fn start(ffmpeg: &str, source: &Source, cam: &Arc<Camera>, seen: &Arc<Seen>, now: impl Fn() -> i64 + Clone + Send + 'static) -> Result<Self, String> {
        let mut readers = vec![];
        // the camera's times, and its headers again at each keyframe
        let keep = ["-map", "0:v:0", "-c", "copy", "-bsf:v", "dump_extra=freq=keyframe", "-muxdelay", "0", "-muxpreload", "0", "-flush_packets", "1", "-f", "mpegts", "pipe:1"];
        let mut video = open(ffmpeg, source, &source.view, &keep, seen, &mut readers)?;
        let look = format!("fps=2,scale={}:{}:flags=area,format=gray", detect::W, detect::H);
        let look = ["-map", "0:v:0", "-vf", &look, "-f", "rawvideo", "pipe:1"];
        let mut looker = match open(ffmpeg, source, source.small.as_deref().unwrap_or(&source.view), &look, seen, &mut readers) {
            Ok(l) => l,
            Err(e) => {
                end(&mut video);
                return Err(e);
            }
        };
        let unfit = Arc::new(Mutex::new(None));
        let latest = Arc::new(Mutex::new(Latest::default()));

        let mut from = video.stdout.take().ok_or("no ffmpeg output")?;
        let (c, no, keep, clock, s) = (cam.clone(), unfit.clone(), latest.clone(), now.clone(), seen.clone());
        let (w, h) = source.size;
        readers.push(thread::spawn(move || {
            let (mut reader, mut ours, mut buf) = (Reader::default(), Clock::default(), vec![0u8; 1 << 16]);
            let (mut headed, mut key_at) = (None::<Vec<u8>>, None::<i64>);
            while let Ok(k @ 1..) = from.read(&mut buf) {
                let came = clock();
                reader.push(&buf[..k], |f| {
                    let key = has_nal(f.data, 5);
                    let why = if f.reordered {
                        Some("its frames refer to later ones")
                    } else if key_at.is_some_and(|t| f.time - t > LONGEST_GOP) {
                        Some("a video could start only every 10 s or more")
                    } else {
                        None
                    };
                    if why.is_some() {
                        *no.lock().expect("unfit lock") = why;
                    }
                    if key {
                        key_at = Some(f.time);
                        let headers = headers(f.data);
                        if headed.as_ref() != Some(&headers) {
                            c.config(f.data, w, h);
                            headed = Some(headers);
                        }
                    }
                    c.sample(ours.ours(f.time, came), f.data, key);
                    s.video();
                    let mut l = keep.lock().expect("latest lock");
                    if key {
                        *l = Latest::default();
                    }
                    if key || l.frames > 0 {
                        l.frames += 1;
                        l.data.extend_from_slice(f.data);
                    }
                });
                if reader.video() == Some(Video::Other) {
                    *no.lock().expect("unfit lock") = Some("it isn't H.264");
                }
            }
        }));

        let mut from = looker.stdout.take().ok_or("no ffmpeg output")?;
        let (c, s, ffmpeg) = (cam.clone(), seen.clone(), ffmpeg.to_string());
        readers.push(thread::spawn(move || {
            let mut gray = vec![0u8; detect::W * detect::H];
            while from.read_exact(&mut gray).is_ok() {
                s.picture();
                let asks = c.gray(now(), &gray, detect::W, detect::H, detect::W);
                if asks.is_empty() {
                    continue;
                }
                // out of the lock: making it takes a moment, and the video goes on
                let last = latest.lock().expect("latest lock").clone();
                if let Some(jpeg) = picture(&ffmpeg, last) {
                    for ask in asks {
                        c.jpeg(ask, jpeg.clone());
                    }
                }
            }
        }));
        Ok(Self { video, looker, readers, unfit })
    }

    /// Why this camera's video can't be kept as it is, once that's clear.
    pub fn unfit(&self) -> Option<&'static str> {
        *self.unfit.lock().expect("unfit lock")
    }

    pub fn ended(&mut self) -> bool {
        [&mut self.video, &mut self.looker].into_iter().any(|c| !matches!(c.try_wait(), Ok(None)))
    }

    pub fn stop(mut self) {
        end(&mut self.video);
        end(&mut self.looker);
        for r in self.readers.drain(..) {
            let _ = r.join();
        }
    }
}

/// A keyframe's headers (SPS, PPS): others mean another video.
fn headers(annexb: &[u8]) -> Vec<u8> {
    let avc = media::annexb_to_avc(annexb);
    let (mut out, mut i) = (vec![], 0);
    while let Some(len) = avc.get(i..i + 4) {
        let n = 4 + u32::from_be_bytes([len[0], len[1], len[2], len[3]]) as usize;
        let Some(nal) = avc.get(i..i + n) else { break };
        if matches!(nal.get(4).map(|b| b & 0x1f), Some(7 | 8)) {
            out.extend_from_slice(nal);
        }
        i += n;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bursts_do_not_shake_the_times() {
        let mut c = Clock::default();
        // 15 a second for an hour, on a clock 100 ppm slow, arriving 5 at a time, 40 to 100 ms late
        let (mut last, mut worst) = (None::<i64>, 0i64);
        for n in 0..54_000i64 {
            let made = n * 66_667;
            let came = (n / 5 * 5 + 4) * 66_667 + made / 10_000 + 40_000 + (n / 5 * 7919) % 60_000;
            let t = c.ours(made + 123_456_789, came);
            if let Some(l) = last.filter(|_| n > 100) {
                worst = worst.max((t - l - 66_667).abs());
            }
            last = Some(t);
            if n > 100 {
                assert!((-50_000..500_000).contains(&(came - t)), "frame {n}: {} µs behind", came - t);
            }
        }
        assert!(worst < 30_000, "{worst} µs uneven");
    }

    #[test]
    fn a_camera_that_starts_over_goes_on_from_now() {
        let mut c = Clock::default();
        assert_eq!(c.ours(900_000_000, 1_000_000), 1_000_000);
        let t = c.ours(0, 1_066_000);
        assert_eq!(t, 1_066_000);
        // never back
        assert!(c.ours(1, 1_066_001) > t);
    }

    #[test]
    fn headers_only() {
        let key = [&[0, 0, 0, 1, 9, 0xf0][..], &[0, 0, 0, 1, 0x67, 1, 2], &[0, 0, 1, 0x68, 3], &[0, 0, 1, 0x65, 9, 9, 9]].concat();
        assert_eq!(headers(&key), [0, 0, 0, 3, 0x67, 1, 2, 0, 0, 0, 2, 0x68, 3]);
        assert_eq!(headers(b"x"), b"");
    }
}
