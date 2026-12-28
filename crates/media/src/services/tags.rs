//! The tags players and galleries read: iTunes', and Apple's date.

use crate::models::about::About;
use crate::services::box_writer::W;
use crate::services::boxes::boxes;

/// The app, as the file's encoder.
const APP: &str = "Old Phone Home Cam";

/// A tag's value, as text.
fn value(w: &mut W, text: &str) {
    w.boxed(*b"data", |w| {
        w.u32(1).u32(0).bytes(text.as_bytes());
    });
}

/// The iTunes tags, with those of `old` that aren't replaced (the cover picture).
pub(super) fn tags(w: &mut W, about: &About, old: &[u8]) {
    let new = [
        (*b"\xa9nam", about.title.as_str()),
        (*b"\xa9ART", &about.source),
        (*b"\xa9alb", &about.home),
        (*b"\xa9day", &about.local),
        (*b"\xa9cmt", &about.comment),
        (*b"\xa9too", APP),
    ];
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
pub(super) fn apple_date(w: &mut W, local: &str) {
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
