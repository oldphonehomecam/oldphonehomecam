//! Synthetic scenes: a fixed room under changing light, with or without something moving.
//! Light changes must never produce motion; things that move must.

use detect::{Closed, Detector, Grouper, Params, H, W};

const FPS: f64 = 2.0;

/// xorshift: deterministic noise without dependencies.
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// A room: textured wall on the left, a flat white cabinet top right, a dark floor with light tiles.
fn room() -> Vec<f32> {
    let mut rng = Rng(42);
    let mut img = vec![0f32; W * H];
    for y in 0..H {
        for x in 0..W {
            let v = if y >= 120 {
                if (x % 40) < 10 && (y % 30) < 8 {
                    210.0
                } else {
                    28.0
                } // floor + tiles
            } else if x >= 190 && (15..95).contains(&y) {
                200.0 // cabinet
            } else {
                95.0 + 55.0 * ((x as f32 * 0.7).sin() * (y as f32 * 0.45).cos()) + 25.0 * rng.unit()
                // texture
            };
            img[y * W + x] = v;
        }
    }
    img
}

/// Something that can be in the scene for some frames.
struct Thing {
    /// position at frame i (top-left), or None when absent
    at: Box<dyn Fn(usize) -> Option<(usize, usize)>>,
    w: usize,
    h: usize,
}

/// A cat-like patch: light fur with dark spots.
const fn fur(x: usize, y: usize) -> f32 {
    if ((x / 4) + (y / 3)).is_multiple_of(3) {
        60.0
    } else {
        225.0
    }
}

/// Render frame i: room under `light(i, x, y)` gain, things on top, sensor noise.
fn render(bg: &[f32], i: usize, light: &dyn Fn(usize, usize, usize) -> f32, things: &[Thing], rng: &mut Rng, noise: f32) -> Vec<u8> {
    let mut f: Vec<f32> = bg.to_vec();
    for t in things {
        if let Some((tx, ty)) = (t.at)(i) {
            for y in ty..(ty + t.h).min(H) {
                for x in tx..(tx + t.w).min(W) {
                    f[y * W + x] = fur(x - tx, y - ty);
                }
            }
        }
    }
    (0..W * H)
        .map(|p| {
            let (x, y) = (p % W, p / W);
            let n = (rng.unit() + rng.unit() - 1.0) * noise;
            (f[p] * light(i, x, y) + n).round().clamp(0.0, 255.0) as u8
        })
        .collect()
}

#[derive(Debug)]
struct Seen {
    motion: Vec<(f64, f64, Vec<[usize; 4]>)>, // start, end, peak boxes
    light: usize,
}

fn run(frames: usize, light: &dyn Fn(usize, usize, usize) -> f32, things: &[Thing], noise: f32, dim: f32) -> Seen {
    let p = Params::default();
    let bg: Vec<f32> = room().iter().map(|v| v * dim).collect();
    let mut det = Detector::new(&p);
    let mut group: Grouper<usize> = Grouper::new(&p);
    let mut rng = Rng(7);
    let mut seen = Seen { motion: vec![], light: 0 };
    let take = |c: Option<Closed<usize>>, seen: &mut Seen| match c {
        Some(Closed::Motion(p)) => seen.motion.push((p.start, p.end, p.peak.map_or_else(Vec::new, |k| k.boxes))),
        Some(Closed::Light(_)) => seen.light += 1,
        None => {}
    };
    for i in 0..frames {
        let f = det.push(&render(&bg, i, light, things, &mut rng, noise));
        let c = group.push(i as f64 / FPS, f, || i);
        take(c, &mut seen);
    }
    let c = group.flush();
    take(c, &mut seen);
    seen
}

const STEP: usize = 100; // light changes happen at frame 100 (50 s), after the 15 s warm-up

const fn steady(_: usize, _: usize, _: usize) -> f32 {
    1.0
}

fn no_motion(name: &str, light: &dyn Fn(usize, usize, usize) -> f32) {
    let s = run(300, light, &[], 2.0, 1.0);
    assert!(s.motion.is_empty(), "{name}: light change reported as motion: {:?}", s.motion);
}

#[test]
fn still_room_is_quiet() {
    no_motion("steady", &steady);
}

#[test]
fn lamp_on() {
    no_motion("lamp on x1.8", &|i, _, _| if i >= STEP { 1.8 } else { 1.0 });
}

#[test]
fn lamp_off() {
    no_motion("lamp off x0.35", &|i, _, _| if i >= STEP { 0.35 } else { 1.0 });
}

#[test]
fn sunset_fade() {
    no_motion("fade to 0.3", &|i, _, _| 1.0 - 0.7 * (i as f32 / 300.0));
}

#[test]
fn uneven_lamp() {
    no_motion("lamp lighting one side", &|i, x, _| if i >= STEP { 0.3 + 1.4 * x as f32 / W as f32 } else { 1.0 });
}

#[test]
fn exposure_pumping() {
    no_motion("gain +-25% every 7 s", &|i, _, _| 1.0 + 0.25 * (std::f32::consts::TAU * i as f32 / FPS as f32 / 7.0).sin());
}

#[test]
fn light_blinking() {
    no_motion("x0.4 every other 15 s", &|i, _, _| if (i / 30) % 2 == 1 { 0.4 } else { 1.0 });
}

/// A 24x16 cat walking left to right across the floor between frames 80 and 140.
fn walker() -> Thing {
    Thing { at: Box::new(|i| (80..140).contains(&i).then(|| (10 + (i - 80) * 5, 130))), w: 24, h: 16 }
}

const fn overlaps_path(b: &[usize; 4]) -> bool {
    // path covers y 130..146 -> blocks 16..18
    b[1] <= 18 && b[3] >= 16
}

#[test]
fn walker_is_one_recording_boxed_on_its_path() {
    let s = run(300, &steady, &[walker()], 2.0, 1.0);
    assert_eq!(s.motion.len(), 1, "{:?}", s.motion);
    let (start, end, boxes) = &s.motion[0];
    assert!((39.0..=42.0).contains(start) && (68.0..=80.0).contains(end), "recording {start}..{end}");
    assert!(boxes.iter().any(overlaps_path), "boxes {boxes:?}");
}

#[test]
fn walker_found_while_the_lamp_switches() {
    let s = run(300, &|i, _, _| if i >= 110 { 1.8 } else { 1.0 }, &[walker()], 2.0, 1.0);
    assert!(!s.motion.is_empty(), "walker lost under a light step");
    assert!(s.motion.iter().all(|(st, _, _)| (39.0..=56.0).contains(st)), "{:?}", s.motion);
}

#[test]
fn walker_found_at_night() {
    // room at 15% brightness with stronger sensor noise; the cat is light fur
    let s = run(300, &steady, &[walker()], 5.0, 0.15);
    assert_eq!(s.motion.len(), 1, "{:?}", s.motion);
}

#[test]
fn object_left_behind_is_absorbed() {
    // walks in for 10 s, then stays put for the rest of the video
    let bag = Thing { at: Box::new(|i| (i >= 80).then(|| (10 + (i.min(100) - 80) * 5, 130))), w: 24, h: 16 };
    let s = run(400, &steady, &[bag], 2.0, 1.0);
    assert_eq!(s.motion.len(), 1, "{:?}", s.motion);
    let (_, end, _) = s.motion[0];
    assert!(end < 50.0 + 10.0 + 10.0, "still object kept the recording open until {end}");
}

#[test]
fn burned_in_clock_is_muted() {
    // a pattern on two adjacent blocks that appears and vanishes every frame, like clock digits
    let clock = Thing { at: Box::new(|i| (i % 2 == 1).then_some((8, 8))), w: 16, h: 8 };
    let s = run(300, &steady, &[clock], 2.0, 1.0);
    assert!(s.motion.is_empty(), "{:?}", s.motion);
}

#[test]
fn scattered_twitches_are_not_motion() {
    // a small thing that flips between two looks every 8 s (a curtain edge, a reflection):
    // each flip is one frame of movement, never a burst
    let flip = Thing { at: Box::new(|i| (i / 16 % 2 == 1).then_some((200, 140))), w: 16, h: 16 };
    let s = run(400, &steady, &[flip], 2.0, 1.0);
    assert!(s.motion.is_empty(), "{:?}", s.motion);
}
