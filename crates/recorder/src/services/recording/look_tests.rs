//! A room, something crossing it, and a device that turns.

use domain::{Between, CameraSettings, Ms, Piece, Recording};

use crate::models::out::Out;
use crate::services::recording::state::Rec;

/// Pieces kept in memory.
#[derive(Default)]
pub(super) struct Mem {
    pub(crate) pieces: Vec<(Piece, Vec<u8>)>,
    pub(crate) removed: usize,
    pub(crate) open: Option<Recording>,
}

impl Out for Mem {
    fn put(&mut self, p: &Piece, bytes: &[u8]) {
        self.pieces.push((p.clone(), bytes.to_vec()));
    }
    fn remove(&mut self, p: &Piece) {
        self.pieces.retain(|(x, _)| x.hash != p.hash);
        self.removed += 1;
    }
    fn open(&mut self, rec: Option<&Recording>) {
        self.open = rec.cloned();
    }
    fn live(&mut self, _: Vec<u8>) {}
    fn live_backlog(&self) -> usize {
        0
    }
    fn now_ms(&self) -> Ms {
        1_800_000_000_000
    }
}

/// A textured room; a bright square crosses it from 20 s to 28 s.
pub(crate) fn frame(t: f64) -> Vec<u8> {
    let (w, h) = (detect::W, detect::H);
    let mut f: Vec<u8> = (0..w * h)
        .map(|i| ((i % w) * 7 + (i / w) * 13 + (i * 31 % 17)) as u8 / 2 + 40)
        .collect();
    if (20.0..28.0).contains(&t) {
        let x0 = ((t - 20.0) * 30.0) as usize;
        for y in 60..120 {
            for x in x0..(x0 + 60).min(w) {
                f[y * w + x] = 250;
            }
        }
    }
    f
}

#[test]
fn turning_the_device_is_not_movement() {
    let (w, h) = (detect::W, detect::H);
    let side = frame(0.0);
    // the same room standing (tall frames, turned a quarter), and on its other side
    let standing: Vec<u8> = (0..w * h).map(|i| side[(i % h) * w + (w - 1 - i / h)]).collect();
    let other_side: Vec<u8> = side.iter().rev().copied().collect();
    for (turned, tall) in [(&standing, true), (&other_side, false)] {
        for tell in [true, false] {
            let settings = CameraSettings {
                between: Between::Nothing,
                ..Default::default()
            };
            let mut r = Rec::new("home", "k-1", settings, Mem::default());
            let mut opened = false;
            for n in 0..(40 * 2) {
                let t_us = i64::from(n) * 500_000;
                if n == 20 && tell {
                    r.turned();
                }
                let asks = match (n < 20 || (n == 20 && tell), tall) {
                    (true, _) => r.gray(t_us, &side, w, h, w),
                    (false, true) => r.gray(t_us, turned, h, w, h),
                    (false, false) => r.gray(t_us, turned, w, h, w),
                };
                opened |= !asks.is_empty() || r.is_recording();
            }
            // told, no recording; untold, the test itself would see none
            assert_eq!(opened, !tell, "tall {tall}, told {tell}");
        }
    }
}
