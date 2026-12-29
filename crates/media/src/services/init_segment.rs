//! The init segment: what a player reads before any fragment.

use crate::models::track::{Codec, Track, TIMESCALE};
use crate::services::box_writer::W;
use crate::services::sample_entry::sample_entry;
pub use crate::services::tag_init::tag_init;

/// `ftyp` + `moov` for one video track, no samples (they all live in fragments).
pub fn init_segment(t: &Track) -> Vec<u8> {
    let mut w = W::new();
    w.boxed(*b"ftyp", |w| {
        w.bytes(b"isom").u32(0x200).bytes(b"isomiso6mp41");
        if matches!(t.codec, Codec::Av1 { .. }) {
            w.bytes(b"av01");
        }
    });
    w.boxed(*b"moov", |w| {
        w.full(*b"mvhd", 0, 0, |w| {
            w.u32(0)
                .u32(0)
                .u32(1000)
                .u32(0)
                .u32(0x0001_0000)
                .u16(0x0100)
                .zeros(10)
                .matrix()
                .zeros(24)
                .u32(2);
        });
        w.boxed(*b"trak", |w| {
            w.full(*b"tkhd", 0, 3, |w| {
                w.u32(0)
                    .u32(0)
                    .u32(1)
                    .u32(0)
                    .u32(0)
                    .zeros(8)
                    .u16(0)
                    .u16(0)
                    .u16(0)
                    .u16(0)
                    .matrix();
                w.u32(u32::from(t.width) << 16).u32(u32::from(t.height) << 16);
            });
            media(w, t);
        });
        w.boxed(*b"mvex", |w| {
            w.full(*b"trex", 0, 0, |w| {
                w.u32(1).u32(1).u32(0).u32(0).u32(0);
            });
        });
    });
    w.0
}

/// The track's `mdia`: its timescale, that it is video, and its sample entry; no samples.
fn media(w: &mut W, t: &Track) {
    w.boxed(*b"mdia", |w| {
        w.full(*b"mdhd", 0, 0, |w| {
            w.u32(0).u32(0).u32(TIMESCALE).u32(0).u16(0x55c4).u16(0);
        });
        w.full(*b"hdlr", 0, 0, |w| {
            w.u32(0).bytes(b"vide").zeros(12).bytes(b"homecam\0");
        });
        w.boxed(*b"minf", |w| {
            w.full(*b"vmhd", 0, 1, |w| {
                w.zeros(8);
            });
            w.boxed(*b"dinf", |w| {
                w.full(*b"dref", 0, 0, |w| {
                    w.u32(1).full(*b"url ", 0, 1, |_| {});
                });
            });
            w.boxed(*b"stbl", |w| {
                w.full(*b"stsd", 0, 0, |w| {
                    w.u32(1);
                    sample_entry(w, t);
                });
                w.full(*b"stts", 0, 0, |w| {
                    w.u32(0);
                });
                w.full(*b"stsc", 0, 0, |w| {
                    w.u32(0);
                });
                w.full(*b"stsz", 0, 0, |w| {
                    w.u32(0).u32(0);
                });
                w.full(*b"stco", 0, 0, |w| {
                    w.u32(0);
                });
            });
        });
    });
}
