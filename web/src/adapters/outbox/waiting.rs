//! The camera's outbox in the Origin Private File System: pieces wait here until the home computer acknowledges
//! them, so nothing is lost while the home computer is unreachable.

use crate::adapters::js::{msg, wait, wait_any};
use crate::adapters::outbox::folders::{entries, subdir};
use crate::adapters::{js, page};
use crate::models::piece_name::piece_name;
use crate::models::res::Res;
use domain::Piece;
use web_sys::{
    FileSystemDirectoryHandle, FileSystemFileHandle, FileSystemGetFileOptions, FileSystemRemoveOptions,
    FileSystemWritableFileStream,
};

/// Most bytes the outbox keeps; past it, the oldest stills go first, then the oldest recordings.
pub const CAP: u64 = 2 << 30;

#[derive(Clone)]
pub struct Outbox {
    pub(crate) dir: FileSystemDirectoryHandle,
    pub(crate) home_id: String,
    pub(crate) camera: String,
}

/// A stored piece and where it is.
#[derive(Clone, Debug)]
pub struct Entry {
    pub piece: Piece,
    /// the recording folder, or `None` for `ready/`
    pub folder: Option<String>,
}

impl recorder::upload::Pending for Entry {
    fn piece(&self) -> &Piece {
        &self.piece
    }
}

impl Outbox {
    pub async fn open(home_id: &str, camera: &str) -> Res<Self> {
        let storage = page::window().navigator().storage();
        let root: FileSystemDirectoryHandle = wait(storage.get_directory()).await?;
        let mut dir = subdir(&root, "outbox").await?;
        for part in [home_id, camera] {
            dir = subdir(&dir, part).await?;
        }
        Ok(Self {
            dir,
            home_id: home_id.into(),
            camera: camera.into(),
        })
    }

    pub(crate) async fn folder(&self, folder: Option<&str>) -> Res<FileSystemDirectoryHandle> {
        match folder {
            None => subdir(&self.dir, "ready").await,
            Some(p) => subdir(&subdir(&self.dir, "p").await?, p).await,
        }
    }

    /// Store a piece, ready to send.
    pub async fn put(&self, p: &Piece, bytes: &[u8]) -> Res<()> {
        let d = self.folder(None).await?;
        let o = FileSystemGetFileOptions::new();
        o.set_create(true);
        let f: FileSystemFileHandle = wait(d.get_file_handle_with_options(&piece_name(p), &o)).await?;
        let w: FileSystemWritableFileStream = wait(f.create_writable()).await?;
        wait_any(w.write_with_u8_array(bytes).map_err(msg)?).await?;
        wait_any(w.close()).await?;
        Ok(())
    }

    pub async fn read(&self, e: &Entry) -> Res<Vec<u8>> {
        let d = self.folder(e.folder.as_deref()).await?;
        let f: FileSystemFileHandle = wait(d.get_file_handle(&piece_name(&e.piece))).await?;
        let file: web_sys::File = wait(f.get_file()).await?;
        Ok(js::bytes(&wait_any(file.array_buffer()).await?))
    }

    pub async fn remove(&self, e: &Entry) -> Res<()> {
        let d = self.folder(e.folder.as_deref()).await?;
        wait_any(d.remove_entry(&piece_name(&e.piece))).await?;
        if let Some(p) = &e.folder {
            // the last piece of a recording takes its folder with it
            if entries(&d).await?.is_empty() {
                self.drop_recording(p).await?;
            }
        }
        Ok(())
    }

    /// Delete a recording's folder and everything in it.
    pub async fn drop_recording(&self, recording: &str) -> Res<()> {
        let o = FileSystemRemoveOptions::new();
        o.set_recursive(true);
        let p = subdir(&self.dir, "p").await?;
        wait_any(p.remove_entry_with_options(recording, &o)).await.map(|_| ())
    }
}
