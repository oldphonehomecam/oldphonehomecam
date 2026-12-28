//! The sign's icon.

use ksni::Icon;

use crate::models::sign::Look;

/// The icon at `size` px: ARGB32, big-endian, drawn with soft edges.
pub(crate) fn icon(look: Look, size: i32) -> Icon {
    let (rgb, filled) = match look {
        Look::Recording => ([0xe5, 0x48, 0x4d], true),
        Look::Running => ([0xb4, 0xb8, 0xc0], false),
        Look::Down => ([0xf5, 0xa5, 0x24], false),
    };
    #[allow(clippy::cast_precision_loss)]
    let n = size as f32;
    let (c, r, w) = (n / 2.0, n * 0.36, n * 0.11);
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            #[allow(clippy::cast_precision_loss)]
            let d = (x as f32 + 0.5 - c).hypot(y as f32 + 0.5 - c);
            // coverage: inside the disc, or within the ring's band, with a 1 px soft edge
            let edge = if filled {
                r - d
            } else {
                w / 2.0 - (d - (r - w / 2.0)).abs()
            };
            let a = (edge + 0.5).clamp(0.0, 1.0);
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            data.extend([(a * 255.0).round() as u8, rgb[0], rgb[1], rgb[2]]);
        }
    }
    Icon {
        width: size,
        height: size,
        data,
    }
}
