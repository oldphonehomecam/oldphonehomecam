//! Reads MP4 boxes.

/// Iterate the boxes in `b`: (type, whole box, body).
pub(super) fn boxes(b: &[u8]) -> impl Iterator<Item = ([u8; 4], &[u8], &[u8])> {
    let mut at = 0usize;
    std::iter::from_fn(move || {
        if at + 8 > b.len() {
            return None;
        }
        let mut size = u32::from_be_bytes(b[at..at + 4].try_into().ok()?) as usize;
        let kind: [u8; 4] = b[at + 4..at + 8].try_into().ok()?;
        let mut head = 8;
        if size == 1 {
            size = u64::from_be_bytes(b.get(at + 8..at + 16)?.try_into().ok()?) as usize;
            head = 16;
        } else if size == 0 {
            size = b.len() - at;
        }
        if size < head || at + size > b.len() {
            return None;
        }
        let whole = &b[at..at + size];
        at += size;
        Some((kind, whole, &whole[head..]))
    })
}

pub(super) fn child(b: &[u8], kind: [u8; 4]) -> Option<&[u8]> {
    boxes(b).find(|(k, ..)| *k == kind).map(|(_, _, body)| body)
}

pub(super) fn be32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

pub(super) fn be64(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_be_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

/// Ticks per second in an `mvhd` or `mdhd`.
pub(crate) fn timescale(header: &[u8]) -> Option<u32> {
    be32(header, if header.first() == Some(&1) { 20 } else { 12 })
}
