//! A tag in an init segment, so that two videos with the same settings are still two pieces.

use crate::services::box_writer::W;
use crate::services::boxes::boxes;

/// The same init segment with `tag` stored in a `udta` box at the end of `moov`.
///
/// Pieces are named by their hash, and two videos from the same encoder settings have
/// byte-identical init segments; tagging each with its recording keeps them separate pieces.
/// Players ignore `udta` contents.
pub fn tag_init(init: &[u8], tag: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(init.len() + tag.len() + 16);
    for (kind, whole, _) in boxes(init) {
        if &kind == b"moov" {
            let mut w = W::new();
            w.boxed(*b"udta", |w| {
                w.boxed(*b"hcam", |w| {
                    w.bytes(tag.as_bytes());
                });
            });
            let size = (whole.len() + w.0.len()) as u32;
            out.extend_from_slice(&size.to_be_bytes());
            out.extend_from_slice(&whole[4..]);
            out.extend_from_slice(&w.0);
        } else {
            out.extend_from_slice(whole);
        }
    }
    out
}
