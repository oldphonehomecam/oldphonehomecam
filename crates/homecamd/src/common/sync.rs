//! The receiving side of the piece exchange, shared by the agent (pieces from cameras) and the
//! server (pieces from agents): answer `Have` with `Want`/`Ack`, assemble binary frames, store.

use std::collections::HashMap;
use std::sync::Mutex;

use proto::{Assembler, Bin, Piece};
use store::db::Store;

#[derive(Default)]
pub struct Inbox {
    offered: HashMap<String, Piece>,
    asm: Assembler,
}

impl Inbox {
    /// Pieces offered by the peer: (wanted, already stored). `allowed` rejects pieces the peer
    /// may not send (another site or camera); `held` ones are only listed (their bytes stay on
    /// the camera) and acknowledged.
    pub fn have(&mut self, store: &Mutex<Store>, pieces: Vec<Piece>, allowed: impl Fn(&Piece) -> bool, held: impl Fn(&Piece) -> bool) -> (Vec<String>, Vec<String>) {
        let (mut want, mut ack) = (vec![], vec![]);
        let mut st = store.lock().expect("store lock");
        for p in pieces {
            if !allowed(&p) || p.size > max_size(p.kind) {
                continue;
            }
            // the owner deleted its period: the sender may drop it
            if p.period.as_deref().is_some_and(|per| crate::common::marks::is_deleted(&st, &p.site, &p.camera, per)) {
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

    /// A binary frame of an offered piece. Returns the hash once the piece is stored.
    pub fn frame(&mut self, store: &Mutex<Store>, h: &Bin, payload: &[u8]) -> Result<Option<String>, String> {
        let Some(size) = self.offered.get(&h.id).map(|p| p.size) else { return Err(format!("piece {} was not offered", h.id)) };
        if h.total != size {
            self.offered.remove(&h.id);
            return Err(format!("piece {}: {size} bytes offered, {} sent", h.id, h.total));
        }
        let Some((hash, bytes)) = self.asm.push(h, payload)? else { return Ok(None) };
        let piece = self.offered.remove(&hash).expect("checked above");
        store.lock().expect("store lock").put(&piece, &bytes).map_err(|e| e.to_string())?;
        Ok(Some(hash))
    }
}

/// Who waits for a frame of a clip pulled from a camera (`pulls`: hash -> waiters); the last
/// frame of a clip ends the wait. `None`: not a pulled clip's frame.
pub fn pull_waiters<T: Clone, S: std::hash::BuildHasher>(pulls: &Mutex<HashMap<String, Vec<T>, S>>, h: &Bin, len: usize) -> Option<Vec<T>> {
    let mut pulls = pulls.lock().expect("pulls lock");
    if h.off + len as u64 >= h.total {
        pulls.remove(&h.id)
    } else {
        pulls.get(&h.id).cloned()
    }
}

/// Answer a viewer's query from a store (`Sites` and `Fetch` are answered by the caller).
pub fn query(store: &Mutex<Store>, q: &proto::Query) -> Result<serde_json::Value, String> {
    use proto::{Kind, Query};
    let st = store.lock().expect("store lock");
    let e = |e: store::db::Error| e.to_string();
    Ok(match q {
        Query::Periods { site, camera, from, to } => serde_json::to_value(st.periods(site, camera, *from, *to).map_err(e)?),
        Query::Stills { site, camera, from, to } => serde_json::to_value(st.pieces(site, camera, Kind::Still, *from, *to).map_err(e)?),
        Query::Recaps { site, camera, from, to } => {
            let mut v = st.pieces(site, camera, Kind::Recap, *from, *to).map_err(e)?;
            v.extend(st.pieces(site, camera, Kind::RecapVideo, *from, *to).map_err(e)?);
            serde_json::to_value(v)
        }
        Query::PeriodPieces { site, camera, period } => serde_json::to_value(st.period_video(site, camera, period).map_err(e)?),
        Query::Sites | Query::Fetch { .. } | Query::Health { .. } | Query::DayRecap { .. } => return Err("not answered here".into()),
    }
    .expect("store types serialize"))
}

/// The binary frames of a stored piece, or `None` if this store lacks it.
pub fn fetch(store: &Mutex<Store>, hash: &str) -> Result<Option<Vec<Vec<u8>>>, String> {
    let bytes = store.lock().expect("store lock").read(hash).map_err(|e| e.to_string())?;
    Ok(bytes.map(|b| proto::piece_frames(hash, &b).collect()))
}

/// The largest piece of each kind a store accepts: pieces are held in memory until complete, so
/// this bounds what one sender can make an agent on a small machine hold.
pub const fn max_size(kind: proto::Kind) -> u64 {
    use proto::Kind;
    match kind {
        Kind::Chunk | Kind::RecapVideo => 16 << 20,
        Kind::Init | Kind::Period => 256 << 10,
        _ => 4 << 20,
    }
}
