//! The receiving side of the piece exchange, shared by the home computer (pieces from cameras) and the
//! server (pieces from home computers): answer `Have` with `Want`/`Ack`, assemble binary frames, store.

use std::collections::HashMap;
use std::sync::Mutex;

use domain::Piece;
use protocol::{Assembler, Bin};
use storage::Store;

use crate::models::piece_size::max_size;

#[derive(Default)]
pub struct Inbox {
    pub(crate) offered: HashMap<String, Piece>,
    pub(crate) asm: Assembler,
}

impl Inbox {
    /// Pieces offered by the other computer: (wanted, already stored). `allowed` rejects pieces the other computer
    /// may not send (another home or camera); `held` ones are only listed (their bytes stay on
    /// the camera) and acknowledged.
    pub fn have(
        &mut self,
        store: &Mutex<Store>,
        pieces: Vec<Piece>,
        allowed: impl Fn(&Piece) -> bool,
        held: impl Fn(&Piece) -> bool,
    ) -> (Vec<String>, Vec<String>) {
        let (mut want, mut ack) = (vec![], vec![]);
        let st = store.lock().expect("store lock");
        for p in pieces {
            if !allowed(&p) || p.size > max_size(p.kind) {
                continue;
            }
            // the owner deleted its recording: the sender may drop it
            if p.recording
                .as_deref()
                .is_some_and(|per| crate::adapters::store::deletes::is_deleted(&st, &p.home_id, &p.camera, per))
            {
                ack.push(p.hash);
                continue;
            }
            if p.kind.is_video() && held(&p) {
                let p = Piece { held: true, ..p };
                match st.pieces().put_held(&p) {
                    Ok(_) => ack.push(p.hash),
                    Err(e) => eprintln!("homecamd: index: {e}"),
                }
                continue;
            }
            match st.pieces().has(&p.hash) {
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
        let Some(size) = self.offered.get(&h.id).map(|p| p.size) else {
            return Err(format!("piece {} was not offered", h.id));
        };
        if h.total != size {
            self.offered.remove(&h.id);
            return Err(format!("piece {}: {size} bytes offered, {} sent", h.id, h.total));
        }
        let Some((hash, bytes)) = self.asm.push(h, payload)? else {
            return Ok(None);
        };
        let piece = self.offered.remove(&hash).expect("checked above");
        Ok(Some((piece, bytes)))
    }

    /// [`Self::take_frame`], and the whole piece only if its bytes match what was offered: for a
    /// receiver that sends it on before a store checks it.
    pub fn take_checked_frame(&mut self, h: &Bin, payload: &[u8]) -> Result<Option<(Piece, Vec<u8>)>, String> {
        match self.take_frame(h, payload)? {
            Some((piece, bytes)) if !piece.matches(&bytes) => {
                Err(format!("piece {} does not match its bytes", piece.hash))
            }
            f => Ok(f),
        }
    }

    /// A binary frame of an offered piece. Returns the hash once the piece is stored.
    pub fn frame(&mut self, store: &Mutex<Store>, h: &Bin, payload: &[u8]) -> Result<Option<String>, String> {
        let Some((piece, bytes)) = self.take_frame(h, payload)? else {
            return Ok(None);
        };
        let hash = piece.hash.clone();
        store
            .lock()
            .expect("store lock")
            .pieces()
            .put(&piece, &bytes)
            .map_err(|e| e.to_string())?;
        Ok(Some(hash))
    }
}
