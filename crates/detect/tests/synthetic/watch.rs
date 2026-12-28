//! What the detector and the grouper see in a scene.

use detect::{Closed, Detector, Grouper, Params};

use crate::scene::{render, room, Rng, Thing};

pub(crate) const FPS: f64 = 2.0;

#[derive(Debug)]
pub(crate) struct Seen {
    pub(crate) motion: Vec<(f64, f64, Vec<[usize; 4]>)>, // start, end, peak boxes
    pub(crate) light: usize,
}

pub(crate) fn run(
    frames: usize,
    light: &dyn Fn(usize, usize, usize) -> f32,
    things: &[Thing],
    noise: f32,
    dim: f32,
) -> Seen {
    let p = Params::default();
    let bg: Vec<f32> = room().iter().map(|v| v * dim).collect();
    let mut det = Detector::new(&p);
    let mut group: Grouper<usize> = Grouper::new(&p);
    let mut rng = Rng(7);
    let mut seen = Seen {
        motion: vec![],
        light: 0,
    };
    let take = |c: Option<Closed<usize>>, seen: &mut Seen| match c {
        Some(Closed::Motion(p)) => seen
            .motion
            .push((p.start, p.end, p.peak.map_or_else(Vec::new, |k| k.boxes))),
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

/// Light that stays the same.
pub(crate) const fn steady(_: usize, _: usize, _: usize) -> f32 {
    1.0
}
