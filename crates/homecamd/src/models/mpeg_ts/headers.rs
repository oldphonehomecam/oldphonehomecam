//! The tables and headers inside MPEG-TS packets.

/// A time stamp of 33 bits in 5 bytes.
pub(crate) fn stamp(b: &[u8]) -> Option<i64> {
    let b: [i64; 5] = [b.first(), b.get(1), b.get(2), b.get(3), b.get(4)].map(|x| x.map_or(-1, |&x| i64::from(x)));
    (b[4] >= 0).then(|| ((b[0] >> 1 & 7) << 30) | (b[1] << 22) | (b[2] >> 1 << 15) | (b[3] << 7) | (b[4] >> 1))
}

/// A table's section, after the pointer to it.
pub(crate) fn table(body: &[u8]) -> Option<&[u8]> {
    body.get(1 + usize::from(*body.first()?)..)
}

/// A frame's header: its times (shown, sent) and how long the header is.
pub(crate) fn header(b: &[u8]) -> Option<((i64, i64), usize)> {
    if b.get(..3)? != [0, 0, 1] {
        return None;
    }
    let (flags, len) = (b.get(7)? >> 6, usize::from(*b.get(8)?));
    let pts = stamp(b.get(9..)?).filter(|_| flags & 2 != 0)?;
    let dts = if flags == 3 { stamp(b.get(14..)?)? } else { pts };
    (9 + len <= b.len()).then_some(((pts, dts), 9 + len))
}
