//! One fragment out of encoded frames.

use crate::models::fragment::Sample;
use crate::services::box_writer::W;

/// `moof` + `mdat` holding `samples` (in decode order, starting with a keyframe for a piece).
pub fn fragment(sequence: u32, samples: &[Sample<'_>]) -> Vec<u8> {
    let base = samples.first().map_or(0, |s| s.time.max(0) as u64);
    let mut w = W::new();
    let mut offset_at = 0;
    w.boxed(*b"moof", |w| {
        w.full(*b"mfhd", 0, 0, |w| {
            w.u32(sequence);
        });
        w.boxed(*b"traf", |w| {
            w.full(*b"tfhd", 0, 0x02_0000, |w| {
                w.u32(1);
            });
            w.full(*b"tfdt", 1, 0, |w| {
                w.u64(base);
            });
            // data offset, sample duration, size and flags present
            w.full(*b"trun", 0, 0x0001 | 0x0100 | 0x0200 | 0x0400, |w| {
                w.u32(samples.len() as u32);
                offset_at = w.0.len();
                w.u32(0);
                for s in samples {
                    let flags = if s.key { 0x0200_0000 } else { 0x0101_0000 };
                    w.u32(s.duration).u32(s.data.len() as u32).u32(flags);
                }
            });
        });
    });
    let data_offset = (w.0.len() + 8) as u32;
    w.0[offset_at..offset_at + 4].copy_from_slice(&data_offset.to_be_bytes());
    let total: usize = samples.iter().map(|s| s.data.len()).sum();
    w.u32((total + 8) as u32).bytes(b"mdat");
    for s in samples {
        w.bytes(s.data);
    }
    w.0
}
