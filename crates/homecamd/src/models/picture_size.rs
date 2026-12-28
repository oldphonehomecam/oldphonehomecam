//! The size and rate of an encoded video.

/// The encoded size for at most `max_h` lines: the input's shape, even numbers.
pub fn out_size((w, h): (u32, u32), max_h: u32) -> (u32, u32) {
    let oh = h.min(max_h.max(2)) & !1;
    let ow = ((u64::from(w) * u64::from(oh) / u64::from(h.max(1))) as u32 + 1) & !1;
    (ow, oh)
}

/// Bits per second at a height (the architecture's H.264 targets).
pub(crate) const fn bitrate(h: u32) -> u32 {
    match h {
        1000.. => 4_000_000,
        700.. => 2_500_000,
        _ => 1_200_000,
    }
}
