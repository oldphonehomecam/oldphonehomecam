//! MPEG-TS as ffmpeg writes it, for the tests.

use crate::models::mpeg_ts::reader::PACKET;

pub(crate) fn packet(pid: u16, starts: bool, body: &[u8]) -> Vec<u8> {
    let mut p = vec![0x47, (pid >> 8) as u8 | if starts { 0x40 } else { 0 }, pid as u8, 0x10];
    let gap = PACKET - 4 - body.len();
    if gap > 0 {
        p[3] = 0x30;
        p.push(gap as u8 - 1);
        p.extend(std::iter::repeat_n(0, gap - 1));
    }
    p.extend_from_slice(body);
    assert_eq!(p.len(), PACKET);
    p
}

pub(crate) fn time(tag: u8, t: i64) -> [u8; 5] {
    [
        tag << 4 | (t >> 30 << 1) as u8 & 0x0e | 1,
        (t >> 22) as u8,
        (t >> 14) as u8 | 1,
        (t >> 7) as u8,
        (t << 1) as u8 | 1,
    ]
}

pub(crate) fn frame(pts: i64, dts: Option<i64>, data: &[u8]) -> Vec<u8> {
    let mut b = vec![0, 0, 1, 0xe0, 0, 0, 0x80];
    match dts {
        Some(d) => b.extend([&[0xc0, 10][..], &time(3, pts), &time(1, d)].concat()),
        None => b.extend([&[0x80, 5][..], &time(2, pts)].concat()),
    }
    b.extend_from_slice(data);
    let first = b.len().min(PACKET - 4);
    let mut out = packet(0x100, true, &b[..first]);
    for part in b[first..].chunks(PACKET - 4) {
        out.extend(packet(0x100, false, part));
    }
    out
}

pub(crate) fn tables(kind: u8) -> Vec<u8> {
    let pat = packet(
        0,
        true,
        &[0, 0, 0xb0, 13, 0, 1, 0xc1, 0, 0, 0, 1, 0xf0, 0x00, 1, 2, 3, 4],
    );
    let pmt = packet(
        0x1000,
        true,
        &[
            0, 2, 0xb0, 18, 0, 1, 0xc1, 0, 0, 0xe1, 0x00, 0xf0, 0, kind, 0xe1, 0x00, 0xf0, 0, 1, 2, 3, 4,
        ],
    );
    [pat, pmt].concat()
}
