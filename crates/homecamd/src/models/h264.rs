//! An H.264 stream (Annex B) in its frames, and what is in one.

/// Cut an Annex B stream with access unit delimiters into access units.
#[derive(Default)]
pub struct AuSplitter {
    pub(crate) buf: Vec<u8>,
}

impl AuSplitter {
    pub fn push(&mut self, data: &[u8], mut on_au: impl FnMut(&[u8])) {
        self.buf.extend_from_slice(data);
        // at the delimiter's start code, with the leading zero of a 4-byte one
        let aud = |b: &[u8], from: usize| {
            (from..b.len().saturating_sub(3))
                .find(|&i| b[i..i + 3] == [0, 0, 1] && b[i + 3] & 0x1f == 9)
                .map(|i| if i > from && b[i - 1] == 0 { i - 1 } else { i })
        };
        let Some(first) = aud(&self.buf, 0) else { return };
        let mut start = first;
        while let Some(next) = aud(&self.buf, start + 4) {
            on_au(&self.buf[start..next]);
            start = next;
        }
        self.buf.drain(..start);
    }
}

pub(crate) fn has_nal(au: &[u8], ty: u8) -> bool {
    au.windows(4).any(|x| x[..3] == [0, 0, 1] && x[3] & 0x1f == ty)
}

/// Annex B SPS/PPS NAL units from a keyframe access unit, for hardware encoders that don't repeat them.
pub(crate) fn extract_headers(au: &[u8]) -> Vec<u8> {
    let avc = media::annexb_to_avc(au);
    let (mut out, mut i) = (vec![], 0);
    while let Some(len) = avc.get(i..i + 4) {
        let n = 4 + u32::from_be_bytes([len[0], len[1], len[2], len[3]]) as usize;
        let Some(nal) = avc.get(i..i + n) else { break };
        if matches!(nal.get(4).map(|b| b & 0x1f), Some(7 | 8)) {
            out.extend_from_slice(&[0, 0, 0, 1]);
            out.extend_from_slice(&nal[4..]);
        }
        i += n;
    }
    out
}

/// A keyframe's headers (SPS, PPS): others mean another video.
pub(crate) fn headers(annexb: &[u8]) -> Vec<u8> {
    let avc = media::annexb_to_avc(annexb);
    let (mut out, mut i) = (vec![], 0);
    while let Some(len) = avc.get(i..i + 4) {
        let n = 4 + u32::from_be_bytes([len[0], len[1], len[2], len[3]]) as usize;
        let Some(nal) = avc.get(i..i + n) else { break };
        if matches!(nal.get(4).map(|b| b & 0x1f), Some(7 | 8)) {
            out.extend_from_slice(nal);
        }
        i += n;
    }
    out
}
