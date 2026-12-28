//! Reads the camera's own video and its small one, and hands them to the recording.

use std::io::Read;
use std::sync::Mutex;

use recorder::Camera;

use crate::actions::camera::seen::Seen;
use crate::adapters::ffmpeg::last_picture::{picture, Latest};
use crate::models::h264::{has_nal, headers};
use crate::models::mpeg_ts::reader::{Frame, Reader, Video};
use crate::services::camera::clock::Clock;

/// A keyframe at least this often, µs: a video starts at one, and so does watching.
pub(crate) const LONGEST_GOP: i64 = 10_000_000;

/// Why a video with this frame can't be kept as it is. `key_at`: the time of the last keyframe.
fn why_not(f: &Frame<'_>, key_at: Option<i64>) -> Option<&'static str> {
    if f.reordered {
        Some("its frames refer to later ones")
    } else if key_at.is_some_and(|t| f.time - t > LONGEST_GOP) {
        Some("a video could start only every 10 s or more")
    } else {
        None
    }
}

/// The camera's own video, until it ends. `clock`: the recording's, µs.
pub(crate) fn read_own(
    from: &mut impl Read,
    camera: &Camera,
    seen: &Seen,
    unfit: &Mutex<Option<&'static str>>,
    latest: &Mutex<Latest>,
    (w, h): (u32, u32),
    clock: impl Fn() -> i64,
) {
    let (mut reader, mut ours, mut buf) = (Reader::default(), Clock::default(), vec![0u8; 1 << 16]);
    let (mut headed, mut key_at) = (None::<Vec<u8>>, None::<i64>);
    while let Ok(k @ 1..) = from.read(&mut buf) {
        let came = clock();
        reader.push(&buf[..k], |f| {
            let key = has_nal(f.data, 5);
            let why = why_not(&f, key_at);
            if why.is_some() {
                *unfit.lock().expect("unfit lock") = why;
            }
            if key {
                key_at = Some(f.time);
                let headers = headers(f.data);
                if headed.as_ref() != Some(&headers) {
                    camera.config(f.data, w, h);
                    headed = Some(headers);
                }
            }
            camera.sample(ours.ours(f.time, came), f.data, key);
            seen.video();
            let mut l = latest.lock().expect("latest lock");
            if key {
                *l = Latest::default();
            }
            if key || l.frames > 0 {
                l.frames += 1;
                l.data.extend_from_slice(f.data);
            }
        });
        if reader.video() == Some(Video::Other) {
            *unfit.lock().expect("unfit lock") = Some("it isn't H.264");
        }
    }
}

/// The small pictures movement is looked for in, until they end.
pub(crate) fn read_small(
    mut from: impl Read,
    camera: &Camera,
    seen: &Seen,
    latest: &Mutex<Latest>,
    ffmpeg: &str,
    now: impl Fn() -> i64,
) {
    let mut gray = vec![0u8; detect::W * detect::H];
    while from.read_exact(&mut gray).is_ok() {
        seen.picture();
        let asks = camera.gray(now(), &gray, detect::W, detect::H, detect::W);
        if asks.is_empty() {
            continue;
        }
        // out of the lock: making it takes a moment, and the video goes on
        let last = latest.lock().expect("latest lock").clone();
        if let Some(jpeg) = picture(ffmpeg, last) {
            for ask in asks {
                camera.jpeg(ask, jpeg.clone());
            }
        }
    }
}
