//! Cut a byte stream of concatenated JPEGs (ffmpeg `-f mjpeg`, a webcam's MJPEG) into frames.
//!
//! Markers are walked properly: segment lengths are skipped, and inside entropy-coded data
//! only an `FF` that is not stuffing (`FF00`) or a restart marker (`FFD0`..`FFD7`) counts,
//! so a stray `FFD9` byte pair inside a segment cannot end a frame early.

pub struct Splitter {
    pub(crate) buf: Vec<u8>,
}

impl Default for Splitter {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) enum Scan {
    Complete(usize),
    NeedMore,
    Corrupt,
}

/// `b` starts with SOI. Find where the image ends (one past EOI).
pub(crate) fn scan(b: &[u8]) -> Scan {
    let mut i = 2;
    loop {
        // at a marker: FF xx (fill bytes FF FF allowed)
        while i < b.len() && b[i] == 0xFF && b.get(i + 1) == Some(&0xFF) {
            i += 1;
        }
        if i + 1 >= b.len() {
            return Scan::NeedMore;
        }
        if b[i] != 0xFF {
            return Scan::Corrupt;
        }
        let m = b[i + 1];
        match m {
            0xD9 => return Scan::Complete(i + 2),
            0xD8 => return Scan::Corrupt, // a new image began: this one was cut short
            0xD0..=0xD7 | 0x01 => i += 2, // no length
            _ => {
                if i + 3 >= b.len() {
                    return Scan::NeedMore;
                }
                let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
                if len < 2 {
                    return Scan::Corrupt;
                }
                i += 2 + len;
                if m == 0xDA {
                    // entropy-coded data until the next real marker
                    loop {
                        if i + 1 >= b.len() {
                            return Scan::NeedMore;
                        }
                        if b[i] == 0xFF && b[i + 1] != 0x00 && !(0xD0..=0xD7).contains(&b[i + 1]) {
                            break;
                        }
                        i += 1;
                    }
                }
            }
        }
    }
}

impl Splitter {
    pub fn new() -> Self {
        Self {
            buf: Vec::with_capacity(1 << 20),
        }
    }

    /// Add bytes; `on_frame` gets every complete JPEG found so far.
    pub fn push(&mut self, data: &[u8], mut on_frame: impl FnMut(&[u8])) {
        self.buf.extend_from_slice(data);
        let mut start = 0;
        loop {
            // find the next SOI
            if let Some(p) = self.buf[start..].windows(2).position(|w| w == [0xFF, 0xD8]) {
                start += p;
            } else {
                // keep a trailing FF, it may be the first half of an SOI
                start = self
                    .buf
                    .len()
                    .saturating_sub(usize::from(self.buf.last() == Some(&0xFF)));
                break;
            }
            match scan(&self.buf[start..]) {
                Scan::Complete(n) => {
                    on_frame(&self.buf[start..start + n]);
                    start += n;
                }
                Scan::NeedMore => break,
                Scan::Corrupt => start += 2, // resync on the next SOI
            }
        }
        self.buf.drain(..start);
        if self.buf.len() > 16 << 20 {
            self.buf.clear(); // nothing sane is that big; drop and resync
        }
    }
}
