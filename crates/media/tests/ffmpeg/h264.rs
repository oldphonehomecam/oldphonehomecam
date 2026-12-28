//! An H.264 stream of ffmpeg's, taken apart as an encoder would give it.

use crate::ffmpeg;

/// The codec's configuration, and each frame with whether it is a keyframe.
pub(crate) struct Stream {
    pub(crate) avcc: Vec<u8>,
    pub(crate) frames: Vec<(Vec<u8>, bool)>,
}

fn nals(b: &[u8]) -> Vec<&[u8]> {
    let mut v = vec![];
    let mut i = 0;
    let mut start = None;
    while i + 3 <= b.len() {
        if b[i] == 0 && b[i + 1] == 0 && b[i + 2] == 1 {
            if let Some(s) = start {
                let mut e = i;
                while e > s && b[e - 1] == 0 {
                    e -= 1;
                }
                v.push(&b[s..e]);
            }
            i += 3;
            start = Some(i);
        } else {
            i += 1;
        }
    }
    if let Some(s) = start {
        v.push(&b[s..]);
    }
    v
}

/// 6 s of baseline H.264, 10 fps, a keyframe every 2 s, with access unit delimiters
pub(crate) fn stream() -> Option<Stream> {
    let es = ffmpeg(&[
        "-f",
        "lavfi",
        "-i",
        "testsrc=size=320x240:rate=10:duration=6",
        "-pix_fmt",
        "yuv420p",
        "-c:v",
        "libx264",
        "-profile:v",
        "baseline",
        "-g",
        "20",
        "-bsf:v",
        "h264_metadata=aud=insert",
        "-f",
        "h264",
        "-",
    ])?;
    let (mut sps, mut pps) = (None, None);
    let mut aus: Vec<(Vec<u8>, bool)> = vec![];
    for n in nals(&es) {
        match n[0] & 0x1f {
            9 => aus.push((vec![], false)),
            7 => sps = Some(n.to_vec()),
            8 => pps = Some(n.to_vec()),
            t => {
                let au = aus.last_mut().unwrap();
                au.0.extend_from_slice(&(n.len() as u32).to_be_bytes());
                au.0.extend_from_slice(n);
                au.1 |= t == 5;
            }
        }
    }
    let (sps, pps) = (sps.unwrap(), pps.unwrap());
    let mut avcc = vec![1, sps[1], sps[2], sps[3], 0xff, 0xe1];
    avcc.extend_from_slice(&(sps.len() as u16).to_be_bytes());
    avcc.extend_from_slice(&sps);
    avcc.push(1);
    avcc.extend_from_slice(&(pps.len() as u16).to_be_bytes());
    avcc.extend_from_slice(&pps);
    Some(Stream { avcc, frames: aus })
}
