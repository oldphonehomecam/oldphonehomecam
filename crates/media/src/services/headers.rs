//! The times and lengths in a file's headers.

use crate::services::boxes::{be32, timescale};

pub(super) fn ticks(us: i64, timescale: u32) -> u64 {
    (i128::from(us.max(0)) * i128::from(timescale) / 1_000_000) as u64
}

/// What the headers are to say.
pub(super) struct Head {
    /// created and changed, seconds since 1904
    pub(crate) at: u64,
    /// a fragmented video's length: Android's gallery reads it only here, not in `mehd`
    pub(super) length_us: Option<i64>,
    /// the movie's ticks per second
    pub(crate) timescale: u32,
}

/// Write a header's number, 4 or 8 bytes long (`wide`).
fn put(body: &mut [u8], at: usize, wide: bool, v: u64) {
    if wide {
        body[at..at + 8].copy_from_slice(&v.to_be_bytes());
    } else {
        body[at..at + 4].copy_from_slice(&u32::try_from(v).unwrap_or(0).to_be_bytes());
    }
}

/// Write `head` in the headers in `b` (a run of boxes), and move its chunk offsets.
pub(super) fn patch(b: &mut [u8], head: &Head, moved: &impl Fn(u64) -> u64) {
    let mut pos = 0;
    while let Some(size) = be32(b, pos)
        .map(|s| s as usize)
        .filter(|&s| s >= 8 && pos + s <= b.len())
    {
        let (kind, body) = b[pos..pos + size].split_at_mut(8);
        match &kind[4..] {
            b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl" => patch(body, head, moved),
            k @ (b"mvhd" | b"tkhd" | b"mdhd")
                if body.len() >= 36 || (k == b"mdhd" && body.len() >= 24 && body[0] == 0) =>
            {
                let wide = body[0] == 1;
                // after the times: ticks per second, or in a track header its id and 4 spare bytes
                let (scale, gap) = if k == b"tkhd" {
                    (head.timescale, 4)
                } else {
                    (timescale(body).unwrap_or(1000), 0)
                };
                let size = if wide { 8 } else { 4 };
                put(body, 4, wide, head.at);
                put(body, 4 + size, wide, head.at);
                if let Some(us) = head.length_us {
                    put(body, 8 + 2 * size + gap, wide, ticks(us, scale));
                }
            }
            b"stco" => {
                for c in body.get_mut(8..).unwrap_or_default().as_chunks_mut::<4>().0 {
                    *c = (moved(u32::from_be_bytes(*c).into()) as u32).to_be_bytes();
                }
            }
            b"co64" => {
                for c in body.get_mut(8..).unwrap_or_default().as_chunks_mut::<8>().0 {
                    *c = moved(u64::from_be_bytes(*c)).to_be_bytes();
                }
            }
            _ => {}
        }
        pos += size;
    }
}
