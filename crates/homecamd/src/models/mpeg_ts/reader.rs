//! Reading MPEG-TS, which ffmpeg gives us a camera's own video in: each frame as the camera made it, with
//! the camera's time. Only what ffmpeg's muxer writes: one program with one video stream.

use crate::models::mpeg_ts::headers::{header, table};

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

pub(crate) const PACKET: usize = 188;

/// 33 bits at 90 kHz
pub(crate) const WRAP: i64 = 1 << 33;

#[derive(Default)]
pub struct Reader {
    /// bytes of a packet still incomplete
    pub(crate) rest: Vec<u8>,
    pub(crate) pmt: Option<u16>,
    pub(crate) stream: Option<(u16, Video)>,
    /// the frame being put together, with its times
    pub(crate) data: Vec<u8>,
    pub(crate) times: Option<(i64, i64)>,
    /// the last time seen, unwrapped
    pub(crate) last: Option<i64>,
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

    pub(crate) fn packet(&mut self, p: &[u8], on_frame: &mut impl FnMut(Frame<'_>)) {
        let starts = p[1] & 0x40 != 0;
        let pid = u16::from(p[1] & 0x1f) << 8 | u16::from(p[2]);
        let from = if p[3] & 0x20 != 0 { 5 + usize::from(p[4]) } else { 4 };
        let Some(body) = p.get(from..).filter(|_| p[3] & 0x10 != 0) else {
            return;
        };
        if pid == 0 && starts {
            // the table of programs: where the (only) one is described
            self.pmt = table(body)
                .and_then(|t| t.get(10..12))
                .map(|b| u16::from(b[0] & 0x1f) << 8 | u16::from(b[1]));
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
    pub(crate) fn done(&mut self, on_frame: &mut impl FnMut(Frame<'_>)) {
        let Some((pts, dts)) = self.times.take() else {
            return self.data.clear();
        };
        // the turn of the clock nearest to the last time
        let turns = self.last.map_or(0, |l| (l - dts + WRAP / 2).div_euclid(WRAP));
        let time = dts + turns * WRAP;
        self.last = Some(time);
        on_frame(Frame {
            data: &self.data,
            time: time * 100 / 9,
            reordered: pts != dts,
        });
        self.data.clear();
    }
}
