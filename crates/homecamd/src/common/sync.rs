//! The receiving side of the piece exchange, shared by the home computer (pieces from cameras) and the
//! server (pieces from home computers): answer `Have` with `Want`/`Ack`, assemble binary frames, store.

use std::collections::HashMap;
use std::sync::Mutex;

use domain::Piece;
use protocol::{Assembler, Bin};
use storage::db::Store;

#[derive(Default)]
pub struct Inbox {
    offered: HashMap<String, Piece>,
    asm: Assembler,
}

impl Inbox {
    /// Pieces offered by the other computer: (wanted, already stored). `allowed` rejects pieces the other computer
    /// may not send (another home or camera); `held` ones are only listed (their bytes stay on
    /// the camera) and acknowledged.
    pub fn have(&mut self, store: &Mutex<Store>, pieces: Vec<Piece>, allowed: impl Fn(&Piece) -> bool, held: impl Fn(&Piece) -> bool) -> (Vec<String>, Vec<String>) {
        let (mut want, mut ack) = (vec![], vec![]);
        let mut st = store.lock().expect("store lock");
        for p in pieces {
            if !allowed(&p) || p.size > max_size(p.kind) {
                continue;
            }
            // the owner deleted its recording: the sender may drop it
            if p.recording.as_deref().is_some_and(|per| crate::common::marks::is_deleted(&st, &p.home_id, &p.camera, per)) {
                ack.push(p.hash);
                continue;
            }
            if p.kind.is_video() && held(&p) {
                let p = Piece { held: true, ..p };
                match st.put_held(&p) {
                    Ok(_) => ack.push(p.hash),
                    Err(e) => eprintln!("homecamd: index: {e}"),
                }
                continue;
            }
            match st.has(&p.hash) {
                Ok(true) => ack.push(p.hash),
                Ok(false) => {
                    want.push(p.hash.clone());
                    self.offered.insert(p.hash.clone(), p);
                }
                Err(e) => eprintln!("homecamd: index: {e}"),
            }
        }
        (want, ack)
    }

    /// Is this piece on its way here?
    pub fn waits_for(&self, hash: &str) -> bool {
        self.offered.contains_key(hash)
    }

    /// Assemble a binary frame of an offered piece without touching the store. Returns `(piece, bytes)`
    /// once complete, so callers can verify and write to disk off the async runtime and store lock.
    pub fn take_frame(&mut self, h: &Bin, payload: &[u8]) -> Result<Option<(Piece, Vec<u8>)>, String> {
        let Some(size) = self.offered.get(&h.id).map(|p| p.size) else { return Err(format!("piece {} was not offered", h.id)) };
        if h.total != size {
            self.offered.remove(&h.id);
            return Err(format!("piece {}: {size} bytes offered, {} sent", h.id, h.total));
        }
        let Some((hash, bytes)) = self.asm.push(h, payload)? else { return Ok(None) };
        let piece = self.offered.remove(&hash).expect("checked above");
        Ok(Some((piece, bytes)))
    }

    /// A binary frame of an offered piece. Returns the hash once the piece is stored.
    pub fn frame(&mut self, store: &Mutex<Store>, h: &Bin, payload: &[u8]) -> Result<Option<String>, String> {
        let Some((piece, bytes)) = self.take_frame(h, payload)? else { return Ok(None) };
        let hash = piece.hash.clone();
        store.lock().expect("store lock").put(&piece, &bytes).map_err(|e| e.to_string())?;
        Ok(Some(hash))
    }
}

/// Who waits for a frame of a video pulled from a camera (`pulls`: hash -> waiters); the last
/// frame of a video ends the wait. `None`: not a pulled video's frame.
pub fn pull_waiters<T: Clone, S: std::hash::BuildHasher>(pulls: &Mutex<HashMap<String, Vec<T>, S>>, h: &Bin, len: usize) -> Option<Vec<T>> {
    let mut pulls = pulls.lock().expect("pulls lock");
    if h.off + len as u64 >= h.total {
        pulls.remove(&h.id)
    } else {
        pulls.get(&h.id).cloned()
    }
}

/// Answer a viewer's query from a store (`Homes` and `Fetch` are answered by the caller).
pub fn query(store: &Mutex<Store>, q: &protocol::Query) -> Result<serde_json::Value, String> {
    use domain::Kind;
    use protocol::Query;
    let st = store.lock().expect("store lock");
    let e = |e: storage::db::Error| e.to_string();
    Ok(match q {
        Query::Recordings { home_id, camera, from, to } => serde_json::to_value(st.recordings(home_id, camera, *from, *to).map_err(e)?),
        Query::Stills { home_id, camera, from, to } => serde_json::to_value(st.pieces(home_id, camera, Kind::Still, *from, *to).map_err(e)?),
        Query::Recaps { home_id, camera, from, to } => {
            let mut v = st.pieces(home_id, camera, Kind::Recap, *from, *to).map_err(e)?;
            v.extend(st.pieces(home_id, camera, Kind::RecapVideo, *from, *to).map_err(e)?);
            serde_json::to_value(v)
        }
        Query::RecordingPieces { home_id, camera, recording } => serde_json::to_value(st.recording_video(home_id, camera, recording).map_err(e)?),
        Query::Homes | Query::Fetch { .. } | Query::Health { .. } | Query::DayRecap { .. } => return Err("not answered here".into()),
    }
    .expect("store types serialize"))
}

/// The binary frames of a stored piece, or `None` if this store lacks it.
pub fn fetch(store: &Mutex<Store>, hash: &str) -> Result<Option<Vec<Vec<u8>>>, String> {
    let bytes = store.lock().expect("store lock").read(hash).map_err(|e| e.to_string())?;
    Ok(bytes.map(|b| protocol::piece_frames(hash, &b).collect()))
}

/// Stream a stored piece's binary frames from disk in 60 KB chunks without holding the store lock
/// or buffering the whole piece in memory. Returns `Ok(true)` if the piece was locally stored
/// (and streamed, or stopped early if the receiver closed), `Ok(false)` if absent/held.
pub async fn stream_piece<T: Send + 'static>(store: &Mutex<Store>, hash: &str, tx: tokio::sync::mpsc::Sender<T>, wrap: fn(bytes::Bytes) -> T) -> Result<bool, String> {
    let Some(path) = store.lock().expect("store lock").path(hash).map_err(|e| e.to_string())? else {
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
            let frame = protocol::encode_bin(&Bin { id: hash.clone(), off, total, ..Default::default() }, &buf[..filled]);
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

/// The largest piece of each kind a store accepts: pieces are held in memory until complete, so
/// this bounds what one sender can make a home computer on a small machine hold.
pub const fn max_size(kind: domain::Kind) -> u64 {
    use domain::Kind;
    match kind {
        Kind::Chunk | Kind::RecapVideo => 16 << 20,
        Kind::Init | Kind::Recording => 256 << 10,
        _ => 4 << 20,
    }
}
