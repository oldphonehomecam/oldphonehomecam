//! Feed a camera from files, as the app would, to check the core against a real home computer:
//! `feed <dir> <computer> <video.h264 (Annex B with AUDs)> <gray.raw (320x184 frames)> <w> <h> <fps>`.
//! Frames go in as fast as they are read; then it waits for the outbox to empty.

use std::time::{Duration, Instant};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [dir, computer, h264, gray, w, h, fps] = &a[..] else {
        eprintln!("usage: feed <dir> <computer> <video.h264> <gray.raw> <w> <h> <fps>");
        std::process::exit(2);
    };
    let (w, h, fps): (u32, u32, i64) = (w.parse().unwrap(), h.parse().unwrap(), fps.parse().unwrap());
    let recorder::Found { home_id, name, .. } = recorder::discover(computer).expect("discover");
    println!(
        "home {name} ({home_id}); camera {}",
        recorder::camera_id(dir.as_ref()).unwrap()
    );
    let camera = recorder::Camera::start(dir.as_ref(), computer, &home_id, "Feed test", false).expect("start");
    let video = std::fs::read(h264).unwrap();
    let gray = std::fs::read(gray).unwrap();
    // access units: split at access unit delimiters (NAL type 9)
    let mut starts = vec![];
    for i in 0..video.len().saturating_sub(4) {
        if video[i..i + 3] == [0, 0, 1] && video[i + 3] & 0x1f == 9 {
            starts.push(if i > 0 && video[i - 1] == 0 { i - 1 } else { i });
        }
    }
    starts.push(video.len());
    let fsize = detect::W * detect::H;
    let (mut config_sent, mut asked) = (false, 0);
    for (n, win) in starts.windows(2).enumerate() {
        let au = &video[win[0]..win[1]];
        let t_us = n as i64 * 1_000_000 / fps;
        let has = |ty: u8| au.windows(4).any(|x| x[..3] == [0, 0, 1] && x[3] & 0x1f == ty);
        if !config_sent && has(7) {
            camera.config(au, w, h);
            config_sent = true;
        }
        if let Some(f) = gray.get(n * fsize..(n + 1) * fsize) {
            for ask in camera.gray(t_us, f, detect::W, detect::H, detect::W) {
                camera.jpeg(ask, b"\xff\xd8 not a real jpeg \xff\xd9".to_vec());
                asked += 1;
            }
        }
        camera.sample(t_us, au, has(5));
    }
    println!("fed {} frames, {asked} pictures asked", starts.len() - 1);
    let t = Instant::now();
    loop {
        // the outbox count is refreshed when the link offers (every 2 s)
        std::thread::sleep(Duration::from_secs(3));
        let s: serde_json::Value = serde_json::from_str(&camera.status()).unwrap();
        if t.elapsed() > Duration::from_secs(90)
            || (s["outbox"][0] == 0 && s["link"].as_str().unwrap_or("").starts_with("connected"))
        {
            println!("{s}");
            break;
        }
    }
    camera.stop();
}
