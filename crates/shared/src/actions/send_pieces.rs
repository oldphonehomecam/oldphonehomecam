//! Sending stored pieces to who asked, and passing on the ones pulled from a camera.

use std::collections::HashMap;
use std::sync::Mutex;

use protocol::Bin;
use storage::Store;

/// Who waits for a frame of a video pulled from a camera (`pulls`: hash -> waiters); the last
/// frame of a video ends the wait. `None`: not a pulled video's frame.
pub fn pull_waiters<T: Clone, S: std::hash::BuildHasher>(
    pulls: &Mutex<HashMap<String, Vec<T>, S>>,
    h: &Bin,
    len: usize,
) -> Option<Vec<T>> {
    let mut pulls = pulls.lock().expect("pulls lock");
    if h.off + len as u64 >= h.total {
        pulls.remove(&h.id)
    } else {
        pulls.get(&h.id).cloned()
    }
}

/// The binary frames of a stored piece, or `None` if this store lacks it.
pub fn fetch(store: &Mutex<Store>, hash: &str) -> Result<Option<Vec<Vec<u8>>>, String> {
    let bytes = store
        .lock()
        .expect("store lock")
        .pieces()
        .read(hash)
        .map_err(|e| e.to_string())?;
    Ok(bytes.map(|b| protocol::piece_frames(hash, &b).collect()))
}

/// Stream a stored piece's binary frames from disk in 60 KB chunks without holding the store lock
/// or buffering the whole piece in memory. Returns `Ok(true)` if the piece was locally stored
/// (and streamed, or stopped early if the receiver closed), `Ok(false)` if absent/held.
pub async fn stream_piece<T: Send + 'static>(
    store: &Mutex<Store>,
    hash: &str,
    tx: tokio::sync::mpsc::Sender<T>,
    wrap: fn(bytes::Bytes) -> T,
) -> Result<bool, String> {
    let Some(path) = store
        .lock()
        .expect("store lock")
        .pieces()
        .path(hash)
        .map_err(|e| e.to_string())?
    else {
        return Ok(false);
    };
    let hash = hash.to_string();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        use std::io::Read;
        let mut f = std::fs::File::open(&path).map_err(|e| e.to_string())?;
        let total = f.metadata().map_err(|e| e.to_string())?.len();
        let mut buf = vec![0u8; protocol::FRAME_PAYLOAD];
        let mut off = 0u64;
        loop {
            let mut filled = 0;
            while filled < buf.len() {
                let n = f.read(&mut buf[filled..]).map_err(|e| e.to_string())?;
                if n == 0 {
                    break;
                }
                filled += n;
            }
            if filled == 0 && off > 0 {
                break;
            }
            let frame = protocol::encode_bin(
                &Bin {
                    id: hash.clone(),
                    off,
                    total,
                    ..Default::default()
                },
                &buf[..filled],
            );
            if tx.blocking_send(wrap(frame.into())).is_err() {
                break;
            }
            off += filled as u64;
            if filled == 0 || off >= total {
                break;
            }
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(true)
}
