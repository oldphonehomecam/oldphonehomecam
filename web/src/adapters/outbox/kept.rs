//! Sent videos kept on this camera for the home, when it keeps video there.

use crate::adapters::js;
use crate::adapters::js::{failure, wait, wait_any};
use crate::adapters::outbox::folders::{entries, file_size, storage_estimate, subdir};
use crate::adapters::outbox::waiting::{Entry, Outbox};
use crate::models::piece_name::{parse_name, piece_name};
use crate::models::res::Res;
use domain::Piece;
use web_sys::{FileSystemFileHandle, FileSystemGetFileOptions, FileSystemWritableFileStream};

impl Outbox {
    /// A sent video, kept for the home: moved out of the way of sending.
    pub async fn keep(&self, e: &Entry) -> Res<()> {
        let bytes = self.read(e).await?;
        let kept = subdir(&self.dir, "kept").await?;
        let o = FileSystemGetFileOptions::new();
        o.set_create(true);
        let f: FileSystemFileHandle = wait(kept.get_file_handle_with_options(&piece_name(&e.piece), &o)).await?;
        let w: FileSystemWritableFileStream = wait(f.create_writable()).await?;
        wait_any(w.write_with_u8_array(&bytes).map_err(failure)?).await?;
        wait_any(w.close()).await?;
        self.remove(e).await
    }

    /// Kept videos, oldest first: (piece, its file name).
    pub(crate) async fn kept_list(&self) -> Res<Vec<(Piece, String)>> {
        let mut list = vec![];
        for (n, h) in entries(&subdir(&self.dir, "kept").await?).await? {
            let size = file_size(&h).await;
            if let Some(p) = parse_name(&self.home_id, &self.camera, &n, size) {
                list.push((p, n));
            }
        }
        list.sort_by_key(|(p, _)| (p.t0, p.seq));
        Ok(list)
    }

    /// A kept video's bytes, by hash.
    pub async fn kept(&self, hash: &str) -> Option<Vec<u8>> {
        let (_, n) = self.kept_list().await.ok()?.into_iter().find(|(p, _)| p.hash == hash)?;
        let kept = subdir(&self.dir, "kept").await.ok()?;
        let f: FileSystemFileHandle = wait(kept.get_file_handle(&n)).await.ok()?;
        let file: web_sys::File = wait(f.get_file()).await.ok()?;
        Some(js::bytes(&wait_any(file.array_buffer()).await.ok()?))
    }

    /// Delete kept videos, oldest first, past `gb`, older than `days` (0: no limit), or while
    /// this home uses more than 80% of what the browser grants it.
    pub async fn prune_kept(&self, gb: u32, days: u32, now: domain::Ms) -> Res<()> {
        let list = self.kept_list().await?;
        let mut total: u64 = list.iter().map(|(p, _)| p.size).sum();
        let (mut usage, quota) = storage_estimate().await;
        let kept = subdir(&self.dir, "kept").await?;
        for (p, n) in list {
            let old = days > 0 && p.t0 < now - i64::from(days) * 86_400_000;
            if !(old || total > u64::from(gb) << 30 || usage > quota / 10 * 8) {
                break;
            }
            wait_any(kept.remove_entry(&n)).await?;
            total -= p.size;
            usage = usage.saturating_sub(p.size);
        }
        Ok(())
    }

    /// The owner deleted a recording: whatever of it is waiting or kept goes.
    pub async fn forget(&self, recording: &str) -> Res<()> {
        let (ready, _) = self.ready().await?;
        for e in ready.iter().filter(|e| e.piece.recording.as_deref() == Some(recording)) {
            self.remove(e).await?;
        }
        let kept = subdir(&self.dir, "kept").await?;
        for (p, n) in self.kept_list().await? {
            if p.recording.as_deref() == Some(recording) {
                wait_any(kept.remove_entry(&n)).await?;
            }
        }
        Ok(())
    }
}
