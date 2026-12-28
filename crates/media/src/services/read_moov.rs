//! Reads the track out of an init segment.

use crate::models::track::{Codec, Track};
use crate::services::boxes::{be32, boxes, child, timescale};

pub(super) struct TrakInfo {
    pub(crate) timescale: u32,
    pub(super) default_duration: u32,
    pub(crate) track: Option<Track>,
}

pub(super) fn read_moov(moov: &[u8]) -> Option<TrakInfo> {
    let trak = child(moov, *b"trak")?;
    let mdia = child(trak, *b"mdia")?;
    let mdhd = child(mdia, *b"mdhd")?;
    let timescale = timescale(mdhd)?;
    let default_duration = child(moov, *b"mvex")
        .and_then(|m| child(m, *b"trex"))
        .and_then(|t| be32(t, 12))
        .unwrap_or(0);
    let stsd = child(mdia, *b"minf")
        .and_then(|m| child(m, *b"stbl"))
        .and_then(|s| child(s, *b"stsd"));
    let track = stsd.and_then(|s| {
        let (kind, _, entry) = boxes(s.get(8..)?).next()?;
        let (width, height) = (
            u16::from_be_bytes(entry.get(24..26)?.try_into().ok()?),
            u16::from_be_bytes(entry.get(26..28)?.try_into().ok()?),
        );
        let config = entry.get(78..)?;
        let codec = match &kind {
            b"avc1" | b"avc3" => Codec::Avc {
                avcc: child(config, *b"avcC")?.to_vec(),
            },
            b"vp09" => {
                let c = child(config, *b"vpcC")?;
                Codec::Vp9 {
                    codec: format!("vp09.{:02}.{:02}.{:02}", c.get(4)?, c.get(5)?, c.get(6)? >> 4),
                }
            }
            b"av01" => {
                let c = child(config, *b"av1C")?;
                let (profile, level, tier) = (c.get(1)? >> 5, c.get(1)? & 0x1f, c.get(2)? >> 7);
                let depth = if c.get(2)? & 0x40 != 0 {
                    if c.get(2)? & 0x20 != 0 {
                        12
                    } else {
                        10
                    }
                } else {
                    8
                };
                Codec::Av1 {
                    codec: format!(
                        "av01.{profile}.{level:02}{}.{depth:02}",
                        if tier == 1 { 'H' } else { 'M' }
                    ),
                    av1c: Some(c.to_vec()),
                }
            }
            _ => return None,
        };
        Some(Track { codec, width, height })
    });
    Some(TrakInfo {
        timescale,
        default_duration,
        track,
    })
}
