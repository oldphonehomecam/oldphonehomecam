//! Changed blocks that touch, as one area.

use crate::models::frame::{GH, GW, NB};

pub(super) struct Comp {
    pub(crate) blocks: Vec<usize>,
    pub(crate) x0: usize,
    pub(crate) y0: usize,
    pub(crate) x1: usize,
    pub(crate) y1: usize,
}

/// 8-connected groups of set blocks with at least `min` blocks.
pub(super) fn components(mask: &[bool], min: usize) -> Vec<Comp> {
    let mut seen = vec![false; NB];
    let mut res = vec![];
    for start in 0..NB {
        if !mask[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        let mut c = Comp {
            blocks: vec![],
            x0: GW,
            y0: GH,
            x1: 0,
            y1: 0,
        };
        let mut stack = vec![start];
        while let Some(i) = stack.pop() {
            let (x, y) = (i % GW, i / GW);
            c.blocks.push(i);
            (c.x0, c.y0, c.x1, c.y1) = (c.x0.min(x), c.y0.min(y), c.x1.max(x), c.y1.max(y));
            for ny in y.saturating_sub(1)..(y + 2).min(GH) {
                for nx in x.saturating_sub(1)..(x + 2).min(GW) {
                    let j = ny * GW + nx;
                    if mask[j] && !seen[j] {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
        if c.blocks.len() >= min {
            res.push(c);
        }
    }
    res
}
