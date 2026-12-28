//! How the init segment names a track's codec.

use crate::models::track::{Codec, Track};
use crate::services::box_writer::W;

pub(super) fn sample_entry(w: &mut W, t: &Track) {
    let kind = match t.codec {
        Codec::Avc { .. } => b"avc1",
        Codec::Vp9 { .. } => b"vp09",
        Codec::Av1 { .. } => b"av01",
    };
    w.boxed(*kind, |w| {
        w.zeros(6)
            .u16(1)
            .zeros(16)
            .u16(t.width)
            .u16(t.height)
            .u32(0x0048_0000)
            .u32(0x0048_0000)
            .u32(0)
            .u16(1);
        let mut name = [0u8; 32];
        name[0] = 7;
        name[1..8].copy_from_slice(b"homecam");
        w.bytes(&name).u16(0x18).u16(0xffff);
        match &t.codec {
            Codec::Avc { avcc } => {
                w.boxed(*b"avcC", |w| {
                    w.bytes(avcc);
                });
            }
            Codec::Vp9 { codec } => {
                // vp09.PP.LL.DD: profile, level, bit depth; 4:2:0, BT.709, limited range
                let p: Vec<u8> = codec.split('.').skip(1).filter_map(|x| x.parse().ok()).collect();
                let (profile, level, depth) = (
                    *p.first().unwrap_or(&0),
                    *p.get(1).unwrap_or(&40),
                    *p.get(2).unwrap_or(&8),
                );
                w.full(*b"vpcC", 1, 0, |w| {
                    w.u8(profile).u8(level).u8(depth << 4 | 1 << 1).u8(1).u8(1).u8(1).u16(0);
                });
            }
            Codec::Av1 { codec, av1c } => {
                w.boxed(*b"av1C", |w| {
                    if let Some(c) = av1c {
                        w.bytes(c);
                    } else {
                        // av01.P.LLT.DD
                        let f: Vec<&str> = codec.split('.').collect();
                        let profile: u8 = f.get(1).and_then(|x| x.parse().ok()).unwrap_or(0);
                        let lt = f.get(2).copied().unwrap_or("08M");
                        let level: u8 = lt.get(..2).and_then(|x| x.parse().ok()).unwrap_or(8);
                        let tier = u8::from(lt.ends_with('H'));
                        let depth: u8 = f.get(3).and_then(|x| x.parse().ok()).unwrap_or(8);
                        let high = u8::from(depth > 8);
                        w.u8(0x81)
                            .u8(profile << 5 | level)
                            .u8(tier << 7 | high << 6 | 0b0000_1100)
                            .u8(0);
                    }
                });
            }
        }
    });
}
