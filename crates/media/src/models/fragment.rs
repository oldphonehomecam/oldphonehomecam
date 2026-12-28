//! The frames that go into a fragment, and the fragments a file is cut into.

use crate::models::track::Track;

/// One encoded frame.
#[derive(Clone, Copy, Debug)]
pub struct Sample<'a> {
    /// for H.264: length-prefixed NAL units (AVC format), see [`annexb_to_avc`](crate::annexb_to_avc)
    pub data: &'a [u8],
    /// decode time, µs (`WebCodecs` `timestamp`; no B-frames, so decode order = presentation order)
    pub time: i64,
    /// µs
    pub duration: u32,
    pub key: bool,
}

/// A fragment found by [`split`](crate::split()): its bytes, time and duration in µs, and whether it starts with
/// a keyframe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fragment {
    pub bytes: Vec<u8>,
    pub start: i64,
    pub duration: i64,
    pub key: bool,
    pub samples: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Split {
    pub init: Vec<u8>,
    pub track: Option<Track>,
    pub fragments: Vec<Fragment>,
    /// the track's ticks per second (fragment times above are already in µs)
    pub timescale: u32,
}
