//! Live video from the recorder on the agent's machine: it writes 10-minute fragmented MP4
//! segments (`*.live.mp4`, an empty `moov` and one `moof`+`mdat` per 2-second GOP), so following
//! the newest one gives live video about one GOP behind, with no second encoder.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crate::live::Live;

/// The newest segment still being written.
fn newest(dir: &Path) -> Option<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).ok()?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(".live.mp4")).collect();
    v.sort();
    v.pop()
}

/// Top-level boxes of `b` that are complete: (type, start, end).
fn boxes(b: &[u8]) -> Vec<([u8; 4], usize, usize)> {
    let mut out = vec![];
    let mut at = 0;
    while at + 8 <= b.len() {
        let mut size = u32::from_be_bytes(b[at..at + 4].try_into().expect("4 bytes")) as usize;
        let kind: [u8; 4] = b[at + 4..at + 8].try_into().expect("4 bytes");
        if size == 1 {
            if at + 16 > b.len() {
                break;
            }
            size = u64::from_be_bytes(b[at + 8..at + 16].try_into().expect("8 bytes")) as usize;
        }
        if size < 8 || at + size > b.len() {
            break;
        }
        out.push((kind, at, at + size));
        at += size;
    }
    out
}


/// Follow `dir`'s newest segment into `live` until the task is aborted. Reads only what was
/// appended since the last look.
pub async fn follow(live: Arc<Live>, site: String, camera: String, dir: PathBuf) {
    use tokio::io::{AsyncReadExt, AsyncSeekExt};
    // each fragment starts with a keyframe (the recorder fragments on keyframes)
    let publish = |bytes: &[u8], init: bool| proto::live_frames(&site, &camera, bytes, init, !init, None).for_each(|f| live.publish(f));
    let mut file = None::<PathBuf>;
    // unconsumed bytes, starting at file offset `pos`
    let (mut pos, mut buf) = (0u64, Vec::<u8>::new());
    loop {
        let now = newest(&dir);
        if now != file {
            file = now;
            buf.clear();
            pos = 0;
            if let Some(f) = &file {
                // a new segment: its init, then from its newest complete fragment on
                if let Ok(b) = tokio::fs::read(f).await {
                    let bx = boxes(&b);
                    if let Some(&(_, _, end)) = bx.iter().find(|(k, ..)| k == b"moov") {
                        publish(&b[..end], true);
                        let from = bx.iter().rev().find(|(k, ..)| k == b"moof").map(|&(_, s, _)| s).unwrap_or(end);
                        pos = from as u64;
                        buf = b[from..].to_vec();
                    } else {
                        file = None; // no moov yet: look again
                    }
                }
            }
        } else if let Some(f) = &file {
            if let Ok(mut h) = tokio::fs::File::open(f).await {
                if h.seek(std::io::SeekFrom::Start(pos + buf.len() as u64)).await.is_ok() {
                    let _ = h.read_to_end(&mut buf).await;
                }
            }
        }
        let bx = boxes(&buf);
        let mut used = 0;
        for w in bx.windows(2) {
            let ((k1, s, _), (k2, _, e)) = (w[0], w[1]);
            if s < used {
                continue;
            }
            if &k1 == b"moof" && &k2 == b"mdat" {
                publish(&buf[s..e], false);
                used = e;
            }
        }
        if used > 0 {
            buf.drain(..used);
            pos += used as u64;
        }
        tokio::time::sleep(Duration::from_millis(400)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_boxes_only() {
        let mut b = vec![];
        for (k, n) in [(b"ftyp", 16u32), (b"moov", 24), (b"moof", 12)] {
            b.extend_from_slice(&n.to_be_bytes());
            b.extend_from_slice(k);
            b.resize(b.len() + n as usize - 8, 0);
        }
        b.truncate(b.len() - 2); // the moof is still being written
        let kinds: Vec<[u8; 4]> = boxes(&b).iter().map(|(k, ..)| *k).collect();
        assert_eq!(kinds, vec![*b"ftyp", *b"moov"]);
    }
}
