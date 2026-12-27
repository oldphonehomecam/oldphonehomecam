//! Reading MPEG-TS, which ffmpeg gives us a camera's own video in: each frame as the camera made it,
//! with the camera's time. Only what ffmpeg's muxer writes: one program with one video stream.

/// What a stream's video is, as its table says.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Video {
    H264,
    Other,
}

/// One frame, in Annex B.
pub struct Frame<'a> {
    pub data: &'a [u8],
    /// the camera's clock, µs; it goes on past the format's 26 hours
    pub time: i64,
    /// it's shown later than it's sent: frames after it refer to it (B-frames)
    pub reordered: bool,
}

const PACKET: usize = 188;
/// 33 bits at 90 kHz
const WRAP: i64 = 1 << 33;

#[derive(Default)]
pub struct Reader {
    /// bytes of a packet still incomplete
    rest: Vec<u8>,
    pmt: Option<u16>,
    stream: Option<(u16, Video)>,
    /// the frame being put together, with its times
    data: Vec<u8>,
    times: Option<(i64, i64)>,
    /// the last time seen, unwrapped
    last: Option<i64>,
}

/// A time stamp of 33 bits in 5 bytes.
fn stamp(b: &[u8]) -> Option<i64> {
    let b: [i64; 5] = [b.first(), b.get(1), b.get(2), b.get(3), b.get(4)].map(|x| x.map_or(-1, |&x| i64::from(x)));
    (b[4] >= 0).then(|| ((b[0] >> 1 & 7) << 30) | (b[1] << 22) | (b[2] >> 1 << 15) | (b[3] << 7) | (b[4] >> 1))
}

impl Reader {
    /// What the video is, once the stream said.
    pub fn video(&self) -> Option<Video> {
        self.stream.map(|s| s.1)
    }

    pub fn push(&mut self, bytes: &[u8], mut on_frame: impl FnMut(Frame<'_>)) {
        let mut all = std::mem::take(&mut self.rest);
        all.extend_from_slice(bytes);
        let mut at = 0;
        while at + PACKET <= all.len() {
            if all[at] != 0x47 {
                // out of step: to the next packet
                at += 1;
                continue;
            }
            self.packet(&all[at..at + PACKET], &mut on_frame);
            at += PACKET;
        }
        all.drain(..at);
        self.rest = all;
    }

    fn packet(&mut self, p: &[u8], on_frame: &mut impl FnMut(Frame<'_>)) {
        let starts = p[1] & 0x40 != 0;
        let pid = u16::from(p[1] & 0x1f) << 8 | u16::from(p[2]);
        let from = if p[3] & 0x20 != 0 { 5 + usize::from(p[4]) } else { 4 };
        let Some(body) = p.get(from..).filter(|_| p[3] & 0x10 != 0) else { return };
        if pid == 0 && starts {
            // the table of programs: where the (only) one is described
            self.pmt = table(body).and_then(|t| t.get(10..12)).map(|b| u16::from(b[0] & 0x1f) << 8 | u16::from(b[1]));
        } else if Some(pid) == self.pmt && starts {
            self.stream = table(body).and_then(|t| {
                let info = usize::from(t.get(10)? & 0x0f) << 8 | usize::from(*t.get(11)?);
                let s = t.get(12 + info..)?;
                let video = if *s.first()? == 0x1b { Video::H264 } else { Video::Other };
                Some((u16::from(s.get(1)? & 0x1f) << 8 | u16::from(*s.get(2)?), video))
            });
        } else if self.stream.is_some_and(|s| s.0 == pid) {
            if starts {
                self.done(on_frame);
                let Some((times, header)) = header(body) else { return };
                self.times = Some(times);
                self.data.extend_from_slice(&body[header..]);
            } else if self.times.is_some() {
                self.data.extend_from_slice(body);
            }
        }
    }

    /// The next frame begins: this one is whole.
    fn done(&mut self, on_frame: &mut impl FnMut(Frame<'_>)) {
        let Some((pts, dts)) = self.times.take() else { return self.data.clear() };
        // the turn of the clock nearest to the last time
        let turns = self.last.map_or(0, |l| (l - dts + WRAP / 2).div_euclid(WRAP));
        let time = dts + turns * WRAP;
        self.last = Some(time);
        on_frame(Frame { data: &self.data, time: time * 100 / 9, reordered: pts != dts });
        self.data.clear();
    }
}

/// A table's section, after the pointer to it.
fn table(body: &[u8]) -> Option<&[u8]> {
    body.get(1 + usize::from(*body.first()?)..)
}

/// A frame's header: its times (shown, sent) and how long the header is.
fn header(b: &[u8]) -> Option<((i64, i64), usize)> {
    if b.get(..3)? != [0, 0, 1] {
        return None;
    }
    let (flags, len) = (b.get(7)? >> 6, usize::from(*b.get(8)?));
    let pts = stamp(b.get(9..)?).filter(|_| flags & 2 != 0)?;
    let dts = if flags == 3 { stamp(b.get(14..)?)? } else { pts };
    (9 + len <= b.len()).then_some(((pts, dts), 9 + len))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet(pid: u16, starts: bool, body: &[u8]) -> Vec<u8> {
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

    fn time(tag: u8, t: i64) -> [u8; 5] {
        [tag << 4 | (t >> 30 << 1) as u8 & 0x0e | 1, (t >> 22) as u8, (t >> 14) as u8 | 1, (t >> 7) as u8, (t << 1) as u8 | 1]
    }

    fn frame(pts: i64, dts: Option<i64>, data: &[u8]) -> Vec<u8> {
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

    fn tables(kind: u8) -> Vec<u8> {
        let pat = packet(0, true, &[0, 0, 0xb0, 13, 0, 1, 0xc1, 0, 0, 0, 1, 0xf0, 0x00, 1, 2, 3, 4]);
        let pmt = packet(0x1000, true, &[0, 2, 0xb0, 18, 0, 1, 0xc1, 0, 0, 0xe1, 0x00, 0xf0, 0, kind, 0xe1, 0x00, 0xf0, 0, 1, 2, 3, 4]);
        [pat, pmt].concat()
    }

    #[test]
    fn frames_come_whole_with_the_camera_s_time() {
        let big: Vec<u8> = (0..1000u32).map(|i| i as u8).collect();
        let near_turn = WRAP - 6000;
        let mut all = vec![1, 2, 3];
        all.extend(tables(0x1b));
        all.extend(frame(near_turn, None, &big));
        all.extend(frame(near_turn + 9000 - WRAP, None, b"after the clock turned"));
        all.extend(frame(9000, Some(6000), b"shown later"));
        all.extend(frame(12000, None, b"never finished"));
        for step in [1, 7, 188, all.len()] {
            let (mut r, mut got) = (Reader::default(), vec![]);
            for part in all.chunks(step) {
                r.push(part, |f| got.push((f.data.to_vec(), f.time, f.reordered)));
            }
            assert_eq!(r.video(), Some(Video::H264));
            assert_eq!(got.len(), 3, "in steps of {step}");
            assert_eq!(got[0].0, big);
            assert_eq!(got[1].1 - got[0].1, 100_000, "9000 ticks are 100 ms, over the turn");
            assert_eq!((got[1].2, got[2].2), (false, true));
        }
    }

    #[test]
    fn another_kind_of_video_is_said() {
        let mut r = Reader::default();
        r.push(&tables(0x24), |_| ());
        assert_eq!(r.video(), Some(Video::Other));
    }
}
