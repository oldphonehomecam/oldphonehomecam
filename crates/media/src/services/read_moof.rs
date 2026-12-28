//! Reads the times out of a fragment.

use crate::services::boxes::{be32, be64, boxes, child};

/// (base decode time, total duration, sample count, first sample is a keyframe), in track units.
pub(super) fn read_moof(moof: &[u8], default_duration: u32) -> Option<(u64, u64, u32, bool)> {
    let traf = child(moof, *b"traf")?;
    let tfhd = child(traf, *b"tfhd")?;
    let tf_flags = be32(tfhd, 0)? & 0xff_ffff;
    let mut at = 8; // version/flags + track id
    if tf_flags & 0x01 != 0 {
        at += 8;
    }
    if tf_flags & 0x02 != 0 {
        at += 4;
    }
    let tf_duration = if tf_flags & 0x08 != 0 {
        be32(tfhd, at)?
    } else {
        default_duration
    };
    if tf_flags & 0x08 != 0 {
        at += 4;
    }
    if tf_flags & 0x10 != 0 {
        at += 4;
    }
    let tf_sample_flags = if tf_flags & 0x20 != 0 { be32(tfhd, at) } else { None };
    let base = child(traf, *b"tfdt")
        .and_then(|t| {
            if t[0] == 1 {
                be64(t, 4)
            } else {
                be32(t, 4).map(u64::from)
            }
        })
        .unwrap_or(0);
    let (mut total, mut count, mut key) = (0u64, 0u32, true);
    for (k, _, trun) in boxes(traf) {
        if &k != b"trun" {
            continue;
        }
        let flags = be32(trun, 0)? & 0xff_ffff;
        let n = be32(trun, 4)?;
        let mut at = 8;
        if flags & 0x001 != 0 {
            at += 4;
        }
        let first_flags = if flags & 0x004 != 0 {
            at += 4;
            be32(trun, at - 4)
        } else {
            None
        };
        for i in 0..n {
            let mut d = tf_duration;
            if flags & 0x100 != 0 {
                d = be32(trun, at)?;
                at += 4;
            }
            if flags & 0x200 != 0 {
                at += 4;
            }
            let mut sf = tf_sample_flags;
            if flags & 0x400 != 0 {
                sf = be32(trun, at);
                at += 4;
            }
            if flags & 0x800 != 0 {
                at += 4;
            }
            if i == 0 && count == 0 {
                let f = first_flags.or(sf);
                key = f.is_none_or(|f| f & 0x0001_0000 == 0);
            }
            total += u64::from(d);
        }
        count += n;
    }
    Some((base, total, count, key))
}
