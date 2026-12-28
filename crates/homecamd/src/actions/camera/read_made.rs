//! Reads what ffmpeg makes, and hands it to the recording. Times come from frame counts, on one clock that
//! keeps running when ffmpeg is restarted (a new size or rate, or ffmpeg dying).

use std::io::Read;
use std::sync::Mutex;

use recorder::Camera;

use crate::actions::camera::seen::Seen;
use crate::adapters::ffmpeg::last_picture;
use crate::adapters::ffmpeg::last_picture::Latest;
use crate::adapters::ffmpeg::pipe::Pipe;
use crate::models::h264::{extract_headers, has_nal, AuSplitter};

pub(crate) fn read_video(
    video: &mut impl Read,
    camera: &Camera,
    latest: &Mutex<Latest>,
    (w, h): (u32, u32),
    fps: u32,
    t0_us: i64,
) {
    let (mut split, mut buf, mut n, mut configured) = (AuSplitter::default(), vec![0u8; 1 << 16], 0i64, false);
    let mut sps_pps = Vec::new();
    while let Ok(k @ 1..) = video.read(&mut buf) {
        split.push(&buf[..k], |au| {
            let key = has_nal(au, 5);
            if !configured && has_nal(au, 7) {
                camera.config(au, w, h);
                sps_pps = extract_headers(au);
                configured = true;
            }
            camera.sample(t0_us + n * 1_000_000 / i64::from(fps), au, key);
            n += 1;
            let mut l = latest.lock().expect("latest lock");
            if key {
                *l = Latest::default();
                if !has_nal(au, 7) && !sps_pps.is_empty() {
                    l.data.extend_from_slice(&sps_pps);
                }
            }
            if key || l.frames > 0 {
                l.frames += 1;
                l.data.extend_from_slice(au);
            }
        });
    }
}

pub(crate) fn read_gray(from: &Pipe, camera: &Camera, sees: &Seen, latest: &Mutex<Latest>, ffmpeg: &str, t0_us: i64) {
    // blocks until ffmpeg opens it for writing
    let Ok(mut f) = from.read() else { return };
    let (mut gray, mut m) = (vec![0u8; detect::W * detect::H], 0i64);
    while f.read_exact(&mut gray).is_ok() {
        let t = t0_us + m * 500_000;
        m += 1;
        sees.video();
        sees.picture();
        let asks = camera.gray(t, &gray, detect::W, detect::H, detect::W);
        if asks.is_empty() {
            continue;
        }
        // out of the lock: making a JPEG happens only when a still or peak is asked for
        let last = latest.lock().expect("latest lock").clone();
        if let Some(jpeg) = last_picture::picture(ffmpeg, last) {
            for ask in asks {
                camera.jpeg(ask, jpeg.clone());
            }
        }
    }
}
