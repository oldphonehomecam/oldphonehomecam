//! What a saved video says about itself: when it was filmed, which camera and home it is from.
//! File managers, galleries and players each read their own place for it, so it's written in all
//! three: the header times (UTC), the iTunes tags, and Apple's date with its time zone.

use crate::models::about::About;
use crate::services::box_writer::W;
use crate::services::boxes::{boxes, child, timescale};
use crate::services::headers::{patch, ticks, Head};
use crate::services::split::split;
use crate::services::tags::{apple_date, tags};

/// Seconds from 1904, where MP4 times start, to 1970.
const EPOCH_1904: i64 = 2_082_844_800;

/// `mp4` (fragmented or not) with `about` written in it; the video itself and any cover picture
/// stay as they are. A fragmented one also gets its length, which its header lacks.
pub fn describe(mp4: &[u8], about: &About) -> Result<Vec<u8>, String> {
    // a plain MP4 has no fragments to split
    let length_us = split(mp4)
        .ok()
        .and_then(|s| Some(s.fragments.last().map(|l| l.start + l.duration)? - s.fragments.first()?.start));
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
        let head = Head {
            at: (about.at / 1000 + EPOCH_1904).max(0) as u64,
            length_us,
            timescale,
        };
        patch(&mut new, &head, &|at| {
            if at >= end as u64 {
                at.wrapping_add_signed(grew)
            } else {
                at
            }
        });
        out.extend(new);
    }
    if found {
        Ok(out)
    } else {
        Err("no moov".into())
    }
}

/// The `moov` box again, with the tags and the `length` of a fragmented video added.
pub(super) fn moov(body: &[u8], about: &About, length: Option<u64>) -> Vec<u8> {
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
            tags(
                w,
                about,
                child(udta, *b"meta")
                    .and_then(|m| child(m.get(4..)?, *b"ilst"))
                    .unwrap_or_default(),
            );
        });
        apple_date(w, &about.local);
    });
    w.0
}
