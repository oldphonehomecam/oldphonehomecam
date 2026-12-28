//! What waits to be sent, oldest first.

use crate::adapters::outbox::folders::{entries, file_size, subdir};
use crate::adapters::outbox::waiting::{CAP, Entry, Outbox};
use crate::models::piece_name::parse_name;
use crate::models::res::Res;
use domain::Kind;
use wasm_bindgen::JsCast;
use web_sys::FileSystemDirectoryHandle;

impl Outbox {
    /// Pieces to send, oldest first, and the outbox's size. Over [`CAP`], the oldest go first.
    /// (Recording folders are from an earlier version, which held a recording back until it closed:
    /// whatever is in them is sent too.)
    pub async fn ready(&self) -> Res<(Vec<Entry>, u64)> {
        let mut out = vec![];
        let mut total = 0u64;
        let mut stills: Vec<(Entry, u64)> = vec![];
        for (n, h) in entries(&self.folder(None).await?).await? {
            let size = file_size(&h).await;
            total += size;
            if let Some(piece) = parse_name(&self.home_id, &self.camera, &n, size) {
                stills.push((Entry { piece, folder: None }, size));
            }
        }
        let mut recordings: Vec<(String, Vec<Entry>, u64)> = vec![];
        for (pname, h) in entries(&subdir(&self.dir, "p").await?).await? {
            let d: FileSystemDirectoryHandle = h.unchecked_into();
            let (mut list, mut size) = (vec![], 0u64);
            for (n, fh) in entries(&d).await? {
                let s = file_size(&fh).await;
                size += s;
                if let Some(piece) = parse_name(&self.home_id, &self.camera, &n, s) {
                    list.push(Entry {
                        piece,
                        folder: Some(pname.clone()),
                    });
                }
            }
            total += size;
            recordings.push((pname, list, size));
        }
        stills.sort_by_key(|(e, _)| e.piece.t0);
        recordings.sort_by(|a, b| a.0.cmp(&b.0));
        while total > CAP && !stills.is_empty() {
            let (e, s) = stills.remove(0);
            self.remove(&e).await?;
            total -= s;
        }
        while total > CAP && !recordings.is_empty() {
            let (p, _, s) = recordings.remove(0);
            self.drop_recording(&p).await?;
            total -= s;
        }
        out.extend(stills.into_iter().map(|(e, _)| e));
        for (_, mut list, _) in recordings {
            // the record last: the home computer shows a recording once its record arrives
            list.sort_by_key(|e| (e.piece.kind == Kind::Recording, e.piece.seq));
            out.extend(list);
        }
        Ok((out, total))
    }
}
