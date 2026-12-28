//! The frames a camera records, a keyframe and those up to the next together.

use media::Sample;

pub(crate) struct Smp {
    pub(crate) data: Vec<u8>,
    pub(crate) time: i64,
    pub(crate) key: bool,
}

/// One keyframe and the frames up to the next (µs since the first frame).
pub(crate) struct Gop {
    pub(crate) t0: i64,
    pub(crate) t1: i64,
    pub(crate) samples: Vec<Smp>,
}

impl Gop {
    pub(crate) fn fragment(&self, seq: u32) -> Vec<u8> {
        let samples: Vec<Sample<'_>> = self
            .samples
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let next = self.samples.get(i + 1).map_or(self.t1, |n| n.time);
                Sample {
                    data: &s.data,
                    time: s.time,
                    duration: (next - s.time).max(1) as u32,
                    key: s.key,
                }
            })
            .collect();
        media::fragment(seq, &samples)
    }
}
