//! The store: a folder of pieces and its index.

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::adapters::error::Result;

const SCHEMA: &str = include_str!("schema.sql");

pub struct Store {
    pub(crate) root: PathBuf,
    pub(crate) db: Connection,
}

/// One handle per subject of the store: `store.pieces().has(hash)`, `store.settings().set(k, v)`.
macro_rules! subjects {
    ($($(#[$doc:meta])* $name:ident => $method:ident),* $(,)?) => {$(
        $(#[$doc])*
        pub struct $name<'a> {
            pub(crate) store: &'a Store,
        }

        impl Store {
            $(#[$doc])*
            pub const fn $method(&self) -> $name<'_> {
                $name { store: self }
            }
        }
    )*};
}

subjects!(
    /// The pieces: their files and index entries.
    Pieces => pieces,
    /// The recordings' records.
    Recordings => recordings,
    /// The home's cameras and their settings.
    Cameras => cameras,
    /// Settings and other values by key.
    Settings => settings,
    /// When each setting last changed, for the home's other computers.
    Changes => changes,
    /// What the next store has not acknowledged yet.
    Forwarding => forwarding,
    /// The home's other computers and what each still lacks.
    Computers => computers,
);

impl Store {
    pub fn open(root: &Path) -> Result<Self> {
        Self::open_with(root, None)
    }

    /// A store whose index may live elsewhere (`None`: in the folder). A home folder on a
    /// network share keeps its files there and the home computer's index on the home computer's own disk
    /// (SQLite over a share is unsafe).
    pub fn open_with(root: &Path, index: Option<&Path>) -> Result<Self> {
        let index = index.map_or_else(|| root.join("index.sqlite"), Path::to_path_buf);
        fs::create_dir_all(root)?;
        if let Some(dir) = index.parent() {
            fs::create_dir_all(dir)?;
        }
        let db = Connection::open(&index)?;
        // the recorder and the home computer are separate processes writing the same store
        db.busy_timeout(std::time::Duration::from_secs(10))?;
        db.execute_batch(SCHEMA)?;
        Ok(Self {
            root: root.to_path_buf(),
            db,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub(super) fn rows(&self, sql: &str, p: impl rusqlite::Params) -> Result<Vec<(String, String)>> {
        let mut st = self.db.prepare(sql)?;
        let r = st.query_map(p, |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(r.collect::<rusqlite::Result<_>>()?)
    }
}
