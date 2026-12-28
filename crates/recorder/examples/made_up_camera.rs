//! A camera of a made-up home, which shows a drawn loop again and again:
//! `made_up_camera <dir> <computer> <home id> <name> <loop>`, where the loop is `<loop>.h264` (Annex B
//! with AUDs), `<loop>.gray` (320x184 frames, one for every 8 of the video) and `<loop>-001.jpg` and on, a
//! picture for each of those. With only `<dir>`: prints the camera's id.
//! `POWER=<battery>,<charging>,<hot>` is what it says about its battery.

use std::sync::Arc;
use std::time::{Duration, Instant};

const FPS: u64 = 15;
const LOOK_EVERY: usize = 8;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir, computer, home_id, name, shown] = &args[..] else {
        println!("{}", recorder::camera_id(args[0].as_ref()).expect("a camera id"));
        return;
    };
    let camera = Arc::new(recorder::Camera::start(dir.as_ref(), computer, home_id, name, true).expect("start"));
    let speaks = camera.clone();
    std::thread::spawn(move || speak(&speaks));
    if let Ok(power) = std::env::var("POWER") {
        let said: Vec<&str> = power.split(',').collect();
        camera.power(said[0].parse().ok(), Some(said[1] == "true"), said[2] == "true");
    }
    film(&camera, shown);
}

/// Takes the owner's voice as a phone would, for as long as it lasts.
fn speak(camera: &recorder::Camera) {
    loop {
        if let Some(voice) = camera.voice() {
            std::thread::sleep(Duration::from_millis(voice.pcm.len() as u64 / 16));
            camera.voiced(None);
        } else {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

fn film(camera: &recorder::Camera, shown: &str) {
    let video = std::fs::read(format!("{shown}.h264")).expect("the loop's video");
    let gray = std::fs::read(format!("{shown}.gray")).expect("what the detector sees");
    let (frames, looks) = (frames(&video), gray.len() / (detect::W * detect::H));
    let begun = Instant::now();
    camera.config(frames[0].0, 1280, 720);
    for n in 0..=u64::MAX {
        let at = n * 1_000_000 / FPS;
        std::thread::sleep(Duration::from_micros(at).saturating_sub(begun.elapsed()));
        let place = (n % frames.len() as u64) as usize;
        let (frame, key) = frames[place];
        if key {
            camera.sample(at as i64, &numbered(frame, n), true);
        } else {
            camera.sample(at as i64, frame, false);
        }
        if place.is_multiple_of(LOOK_EVERY) {
            let look = place / LOOK_EVERY % looks;
            let seen = &gray[look * detect::W * detect::H..][..detect::W * detect::H];
            for ask in camera.gray(at as i64, seen, detect::W, detect::H, detect::W) {
                let mut picture = std::fs::read(format!("{shown}-{:03}.jpg", look + 1)).expect("a picture");
                picture.extend(n.to_be_bytes());
                camera.jpeg(ask, picture);
            }
        }
    }
}

/// The frames of a video made with access unit delimiters, and whether each is a key frame.
fn frames(video: &[u8]) -> Vec<(&[u8], bool)> {
    let begins = |i: &usize| video[*i..*i + 4] == [0, 0, 0, 1] && video[*i + 4] & 31 == 9;
    let starts: Vec<usize> = (0..video.len().saturating_sub(5)).filter(begins).collect();
    let ends = starts.iter().copied().skip(1).chain([video.len()]);
    let frame = |(&start, end): (&usize, usize)| {
        let frame = &video[start..end];
        (frame, frame.windows(4).any(|w| w[..3] == [0, 0, 1] && w[3] & 31 == 5))
    };
    starts.iter().zip(ends).map(frame).collect()
}

/// The frame with a filler that holds a number: the same loop again is another video, as pieces are kept
/// by what is in them.
fn numbered(frame: &[u8], n: u64) -> Vec<u8> {
    let mut frame = frame.to_vec();
    frame.extend([0, 0, 0, 1, 12]);
    frame.extend(format!("{n:020}").bytes());
    frame.push(0x80);
    frame
}
