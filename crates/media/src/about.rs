//! What a saved video says about itself: when it was filmed, which camera and home it is from.
//! File managers, galleries and players each read their own place for it, so it's written in all
//! three: the header times (UTC), the iTunes tags, and Apple's date with its time zone.

use super::{be32, boxes, child, split, timescale, W};

/// The app, as the file's encoder.
const APP: &str = "Old Phone Home Cam";
/// Seconds from 1904, where MP4 times start, to 1970.
const EPOCH_1904: i64 = 2_082_844_800;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct About {
    pub title: String,
    /// who made it (the "artist"): the camera, or the home for a whole day
    pub source: String,
    /// what it belongs to (the "album"): the home
    pub home: String,
    pub comment: String,
    /// when it was filmed, UTC ms
    pub at: i64,
    /// the same as the home's clock showed it: `2026-12-21T20:15:03-0300`
    pub local: String,
}

/// `mp4` (fragmented or not) with `about` written in it; the video itself and any cover picture
/// stay as they are. A fragmented one also gets its length, which its header lacks.
pub fn describe(mp4: &[u8], about: &About) -> Result<Vec<u8>, String> {
    // a plain MP4 has no fragments to split
    let length_us = split(mp4).ok().and_then(|s| Some(s.fragments.last().map(|l| l.start + l.duration)? - s.fragments.first()?.start));
    let mut out = Vec::with_capacity(mp4.len() + 2048);
    let mut found = false;
    for (kind, whole, body) in boxes(mp4) {
        if &kind != b"moov" || found {
            out.extend_from_slice(whole);
            continue;
        }
        found = true;
        let end = out.len() + whole.len();
        let timescale = child(body, *b"mvhd").and_then(timescale).unwrap_or(1000);
        let mut new = moov(body, about, length_us.map(|us| ticks(us, timescale)));
        // what comes after it moves by as much as it grew
        let grew = new.len() as i64 - whole.len() as i64;
        let head = Head { at: (about.at / 1000 + EPOCH_1904).max(0) as u64, length_us, timescale };
        patch(&mut new, &head, &|at| if at >= end as u64 { at.wrapping_add_signed(grew) } else { at });
        out.extend(new);
    }
    if found {
        Ok(out)
    } else {
        Err("no moov".into())
    }
}

fn ticks(us: i64, timescale: u32) -> u64 {
    (i128::from(us.max(0)) * i128::from(timescale) / 1_000_000) as u64
}

/// The `moov` box again, with the tags and the `length` of a fragmented video added.
fn moov(body: &[u8], about: &About, length: Option<u64>) -> Vec<u8> {
    let udta = child(body, *b"udta").unwrap_or_default();
    let mut w = W::new();
    w.boxed(*b"moov", |w| {
        for (kind, whole, inner) in boxes(body) {
            match (&kind, length) {
                (b"udta" | b"meta", _) => {}
                (b"mvex", Some(length)) if child(inner, *b"mehd").is_none() => {
                    w.boxed(kind, |w| {
                        w.full(*b"mehd", 1, 0, |w| {
                            w.u64(length);
                        });
                        w.bytes(inner);
                    });
                }
                _ => {
                    w.bytes(whole);
                }
            }
        }
        w.boxed(*b"udta", |w| {
            for (_, whole, _) in boxes(udta).filter(|b| &b.0 != b"meta") {
                w.bytes(whole);
            }
            // `meta` has a version first
            tags(w, about, child(udta, *b"meta").and_then(|m| child(m.get(4..)?, *b"ilst")).unwrap_or_default());
        });
        apple_date(w, &about.local);
    });
    w.0
}

/// A tag's value, as text.
fn value(w: &mut W, text: &str) {
    w.boxed(*b"data", |w| {
        w.u32(1).u32(0).bytes(text.as_bytes());
    });
}

/// The iTunes tags, with those of `old` that aren't replaced (the cover picture).
fn tags(w: &mut W, about: &About, old: &[u8]) {
    let new = [(*b"\xa9nam", about.title.as_str()), (*b"\xa9ART", &about.source), (*b"\xa9alb", &about.home), (*b"\xa9day", &about.local), (*b"\xa9cmt", &about.comment), (*b"\xa9too", APP)];
    w.full(*b"meta", 0, 0, |w| {
        w.full(*b"hdlr", 0, 0, |w| {
            w.u32(0).bytes(b"mdirappl").zeros(9);
        });
        w.boxed(*b"ilst", |w| {
            for (kind, text) in new.iter().filter(|t| !t.1.is_empty()) {
                w.boxed(*kind, |w| value(w, text));
            }
            for (_, whole, _) in boxes(old).filter(|b| new.iter().all(|n| n.0 != b.0)) {
                w.bytes(whole);
            }
        });
    });
}

/// Apple's own date, the only one with a time zone, laid out as phones' cameras do (this `meta`
/// has no version).
fn apple_date(w: &mut W, local: &str) {
    w.boxed(*b"meta", |w| {
        w.full(*b"hdlr", 0, 0, |w| {
            w.u32(0).bytes(b"mdta").zeros(13);
        });
        w.full(*b"keys", 0, 0, |w| {
            w.u32(1).boxed(*b"mdta", |w| {
                w.bytes(b"com.apple.quicktime.creationdate");
            });
        });
        w.boxed(*b"ilst", |w| {
            // named by its place in `keys`
            w.boxed(1u32.to_be_bytes(), |w| value(w, local));
        });
    });
}

/// What the headers are to say.
struct Head {
    /// created and changed, seconds since 1904
    at: u64,
    /// a fragmented video's length: Android's gallery reads it only here, not in `mehd`
    length_us: Option<i64>,
    /// the movie's ticks per second
    timescale: u32,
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
fn patch(b: &mut [u8], head: &Head, moved: &impl Fn(u64) -> u64) {
    let mut pos = 0;
    while let Some(size) = be32(b, pos).map(|s| s as usize).filter(|&s| s >= 8 && pos + s <= b.len()) {
        let (kind, body) = b[pos..pos + size].split_at_mut(8);
        match &kind[4..] {
            b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl" => patch(body, head, moved),
            k @ (b"mvhd" | b"tkhd" | b"mdhd") if body.len() >= 36 || (k == b"mdhd" && body.len() >= 24 && body[0] == 0) => {
                let wide = body[0] == 1;
                // after the times: ticks per second, or in a track header its id and 4 spare bytes
                let (scale, gap) = if k == b"tkhd" { (head.timescale, 4) } else { (timescale(body).unwrap_or(1000), 0) };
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
