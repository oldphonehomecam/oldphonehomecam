//! Cuts a fragmented MP4 into its init segment and fragments.

use crate::models::fragment::{Fragment, Split};
use crate::models::track::TIMESCALE;
use crate::services::boxes::boxes;
use crate::services::read_moof::read_moof;
use crate::services::read_moov::read_moov;

/// Split a fragmented MP4 into its init segment and fragments (`moof` with its `mdat`, plus any
/// `styp`/`sidx`/`prft` right before it). Times are converted to µs.
pub fn split(mp4: &[u8]) -> Result<Split, String> {
    let (mut init, mut info, mut fragments, mut pending) = (Vec::new(), None, Vec::new(), Vec::new());
    let mut cur: Option<(Vec<u8>, u64, u64, u32, bool)> = None;
    for (kind, whole, body) in boxes(mp4) {
        match &kind {
            b"ftyp" | b"moov" if fragments.is_empty() && cur.is_none() => {
                init.extend_from_slice(whole);
                if &kind == b"moov" {
                    info = read_moov(body);
                }
            }
            b"moof" => {
                let ti = info.as_ref().ok_or("moof before moov")?;
                let (base, dur, n, key) = read_moof(body, ti.default_duration).ok_or("unreadable moof")?;
                let mut bytes = std::mem::take(&mut pending);
                bytes.extend_from_slice(whole);
                cur = Some((bytes, base, dur, n, key));
            }
            b"mdat" => {
                let (mut bytes, base, dur, n, key) = cur.take().ok_or("mdat without moof")?;
                bytes.extend_from_slice(whole);
                let ts = info
                    .as_ref()
                    .map_or_else(|| i64::from(TIMESCALE), |i| i64::from(i.timescale))
                    .max(1);
                let us = |v: u64| (i128::from(v) * 1_000_000 / i128::from(ts)) as i64;
                fragments.push(Fragment {
                    bytes,
                    start: us(base),
                    duration: us(dur),
                    key,
                    samples: n,
                });
            }
            b"styp" | b"sidx" | b"prft" => pending.extend_from_slice(whole),
            _ => {}
        }
    }
    if init.is_empty() {
        return Err("no init segment (ftyp/moov)".into());
    }
    // ffmpeg's last fragment may lack durations; use the gap to the next where it's missing
    for i in 0..fragments.len().saturating_sub(1) {
        if fragments[i].duration == 0 {
            fragments[i].duration = fragments[i + 1].start - fragments[i].start;
        }
    }
    let timescale = info.as_ref().map_or(TIMESCALE, |i| i.timescale);
    Ok(Split {
        init,
        track: info.and_then(|i| i.track),
        fragments,
        timescale,
    })
}
