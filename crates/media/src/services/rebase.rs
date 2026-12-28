//! Moves fragments to another time.

use crate::services::boxes::boxes;
use crate::services::split::split;

/// `frag` (a `moof` and its `mdat`) with its decode times (`tfdt`) moved `add` ticks later:
/// joins fragments from files whose timelines each start at zero into one timeline.
pub fn rebase(frag: &[u8], add: u64) -> Vec<u8> {
    let mut out = frag.to_vec();
    let base = frag.as_ptr() as usize;
    let mut at = vec![];
    for (k, _, body) in boxes(frag) {
        if &k != b"moof" {
            continue;
        }
        for (k, _, traf) in boxes(body) {
            if &k != b"traf" {
                continue;
            }
            for (k, _, tfdt) in boxes(traf) {
                if &k == b"tfdt" && !tfdt.is_empty() {
                    at.push((tfdt.as_ptr() as usize - base, tfdt[0]));
                }
            }
        }
    }
    for (o, version) in at {
        if version == 1 {
            let v = u64::from_be_bytes(out[o + 4..o + 12].try_into().expect("tfdt v1 has 8 bytes")).wrapping_add(add);
            out[o + 4..o + 12].copy_from_slice(&v.to_be_bytes());
        } else {
            let v = u64::from(u32::from_be_bytes(
                out[o + 4..o + 8].try_into().expect("tfdt v0 has 4 bytes"),
            ))
            .wrapping_add(add) as u32;
            out[o + 4..o + 8].copy_from_slice(&v.to_be_bytes());
        }
    }
    out
}

/// The first decode time (`tfdt`, in ticks) of a fragment.
fn first_tfdt(frag: &[u8]) -> Option<u64> {
    for (k, _, body) in boxes(frag) {
        if &k != b"moof" {
            continue;
        }
        for (_, _, traf) in boxes(body).filter(|b| &b.0 == b"traf") {
            for (k, _, t) in boxes(traf) {
                if &k == b"tfdt" && t.len() >= 8 {
                    return Some(if t[0] == 1 {
                        u64::from_be_bytes(t.get(4..12)?.try_into().ok()?)
                    } else {
                        u64::from(u32::from_be_bytes(t[4..8].try_into().ok()?))
                    });
                }
            }
        }
    }
    None
}

/// A fragmented MP4 whose times start at zero: a video cut from the middle of a recording plays
/// from 0:00 in any player, not from where it sat in that recording.
pub fn from_zero(mp4: &[u8]) -> Result<Vec<u8>, String> {
    let s = split(mp4)?;
    let first = s.fragments.first().and_then(|f| first_tfdt(&f.bytes)).unwrap_or(0);
    let mut out = s.init;
    for f in &s.fragments {
        out.extend(rebase(&f.bytes, 0u64.wrapping_sub(first)));
    }
    Ok(out)
}
