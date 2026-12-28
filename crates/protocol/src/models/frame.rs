//! Piece bytes and live video: binary frames small enough for a WebRTC data channel.

use serde::{Deserialize, Serialize};

/// Largest binary frame payload: safe for data channels in every browser.
pub const FRAME_PAYLOAD: usize = 60 * 1024;

/// Header of a binary frame. `id` is a piece hash, or `live/<home_id>/<camera>` for live video.
/// Both are split into frames of at most [`FRAME_PAYLOAD`] bytes: `off` is the byte offset in
/// the piece (or the live fragment) and `total` its size. Live only: on the first frame of a
/// fragment (`off` 0), `init` marks the init segment and `key` a fragment that starts with a
/// keyframe; `ts` is its media time.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct Bin {
    pub id: String,
    pub off: u64,
    pub total: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub key: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub init: bool,
    /// media time of a live frame, microseconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ts: Option<i64>,
}

/// `[u16 header length, big-endian][header JSON][payload]`
pub fn encode_bin(h: &Bin, payload: &[u8]) -> Vec<u8> {
    let head = serde_json::to_vec(h).expect("header serializes");
    let mut out = Vec::with_capacity(2 + head.len() + payload.len());
    out.extend_from_slice(&(head.len() as u16).to_be_bytes());
    out.extend_from_slice(&head);
    out.extend_from_slice(payload);
    out
}

pub fn decode_bin(b: &[u8]) -> Option<(Bin, &[u8])> {
    let n = u16::from_be_bytes([*b.first()?, *b.get(1)?]) as usize;
    let h = serde_json::from_slice(b.get(2..2 + n)?).ok()?;
    Some((h, &b[2 + n..]))
}

/// `bytes` as binary frames under `first`'s id; its flags and time go on the first frame only.
pub fn frames(first: Bin, bytes: &[u8]) -> impl Iterator<Item = Vec<u8>> + '_ {
    let total = bytes.len() as u64;
    let n = bytes.len().div_ceil(FRAME_PAYLOAD).max(1);
    (0..n).map(move |i| {
        let a = i * FRAME_PAYLOAD;
        let b = (a + FRAME_PAYLOAD).min(bytes.len());
        let h = if i == 0 {
            Bin {
                off: 0,
                total,
                ..first.clone()
            }
        } else {
            Bin {
                id: first.id.clone(),
                off: a as u64,
                total,
                ..Default::default()
            }
        };
        encode_bin(&h, &bytes[a..b])
    })
}

/// The binary frames of a whole piece.
pub fn piece_frames<'a>(hash: &'a str, bytes: &'a [u8]) -> impl Iterator<Item = Vec<u8>> + 'a {
    frames(
        Bin {
            id: hash.into(),
            ..Default::default()
        },
        bytes,
    )
}

/// The binary frames of one live fragment (an init segment, or media from a camera).
pub fn live_frames<'a>(
    home_id: &str,
    camera: &str,
    bytes: &'a [u8],
    init: bool,
    key: bool,
    ts: Option<i64>,
) -> impl Iterator<Item = Vec<u8>> + 'a {
    frames(
        Bin {
            id: format!("live/{home_id}/{camera}"),
            init,
            key,
            ts,
            ..Default::default()
        },
        bytes,
    )
}

/// Collects the frames of pieces that arrive in order (each piece's frames in sequence; pieces
/// may interleave). Returns a piece's bytes once complete.
#[derive(Default)]
pub struct Assembler {
    pub(crate) open: std::collections::HashMap<String, Vec<u8>>,
}

impl Assembler {
    pub fn push(&mut self, h: &Bin, payload: &[u8]) -> Result<Option<(String, Vec<u8>)>, String> {
        if h.total > 512 << 20 {
            return Err(format!("piece {} too large: {} bytes", h.id, h.total));
        }
        let buf = if h.off == 0 {
            self.open
                .entry(h.id.clone())
                .or_insert_with(|| Vec::with_capacity((h.total as usize).min(16 << 20)))
        } else {
            self.open.entry(h.id.clone()).or_default()
        };
        if buf.len() as u64 != h.off {
            let have = buf.len();
            self.open.remove(&h.id);
            return Err(format!("piece {}: expected offset {have}, got {}", h.id, h.off));
        }
        buf.extend_from_slice(payload);
        if buf.len() as u64 >= h.total {
            let bytes = self.open.remove(&h.id).unwrap_or_default();
            return Ok(Some((h.id.clone(), bytes)));
        }
        Ok(None)
    }
}
