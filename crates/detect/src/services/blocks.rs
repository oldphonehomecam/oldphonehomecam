//! Two frames compared block by block, whatever the light does.

use crate::models::frame::{B, GH, GW, W};

#[derive(Clone, Copy, Default)]
pub(super) struct BlockPair {
    ma: f32,
    sa: f32,
    mb: f32,
    sb: f32,
    corr: f32,
    pub(super) dsd: f32, // std of (a - b) with the mean removed
}

pub(super) fn block_stats(a: &[f32], b: &[f32], out: &mut [BlockPair]) {
    let n = (B * B) as f64;
    for by in 0..GH {
        for bx in 0..GW {
            let (mut sa, mut sb, mut saa, mut sbb, mut sab) = (0f64, 0f64, 0f64, 0f64, 0f64);
            for y in by * B..(by + 1) * B {
                let r = y * W + bx * B;
                for (&p, &q) in a[r..r + B].iter().zip(&b[r..r + B]) {
                    let (p, q) = (f64::from(p), f64::from(q));
                    sa += p;
                    sb += q;
                    saa += p * p;
                    sbb += q * q;
                    sab += p * q;
                }
            }
            let (ma, mb) = (sa / n, sb / n);
            let (va, vb, cov) = (
                (saa / n - ma * ma).max(0.0),
                (sbb / n - mb * mb).max(0.0),
                sab / n - ma * mb,
            );
            let corr = if va > 0.0 && vb > 0.0 {
                cov / (va * vb).sqrt()
            } else {
                0.0
            };
            out[by * GW + bx] = BlockPair {
                ma: ma as f32,
                sa: va.sqrt() as f32,
                mb: mb as f32,
                sb: vb.sqrt() as f32,
                corr: corr as f32,
                dsd: (va + vb - 2.0 * cov).max(0.0).sqrt() as f32,
            };
        }
    }
}

/// Per block, the median brightness ratio a/b over its 5x5 neighbourhood: the local light change.
pub(super) fn local_gain(s: &[BlockPair], out: &mut [f32]) {
    let ratio: Vec<f32> = s.iter().map(|b| (b.ma + 4.0) / (b.mb + 4.0)).collect();
    let mut win = Vec::with_capacity(25);
    for by in 0..GH {
        for bx in 0..GW {
            win.clear();
            for y in by.saturating_sub(2)..(by + 3).min(GH) {
                for x in bx.saturating_sub(2)..(bx + 3).min(GW) {
                    win.push(ratio[y * GW + x]);
                }
            }
            win.sort_by(f32::total_cmp);
            out[by * GW + bx] = win[win.len() / 2].clamp(0.1, 10.0);
        }
    }
}

/// Is block a different from block b, allowing for light change g and noise n?
pub(super) fn differs(s: &BlockPair, g: f32, n: f32) -> bool {
    let tex = (3.0 * n).max(4.0); // below this std a block has no usable structure
    let expect = g * s.sb; // b's contrast under a's light
    match (s.sa >= tex, expect >= tex) {
        (true, true) => s.corr < 0.5, // same texture?
        (false, false) => (s.ma - g * s.mb).abs() > (4.0 * n).max(12.0).max(0.25 * s.ma.max(g * s.mb)), // same tone?
        _ => s.sa > 2.5 * expect.max(tex) || expect > 2.5 * s.sa.max(tex), // texture appeared or vanished
    }
}
