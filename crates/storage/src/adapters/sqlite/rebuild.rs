//! The index again, out of the files' names.

use std::fs;
use std::path::PathBuf;

use domain::{Kind, Piece};

use crate::adapters::error::Result;
use crate::adapters::files::home_folder::read_dirs;
use crate::adapters::sqlite::store::Store;

impl Store {
    /// Rebuild the index from the files (after a lost or damaged index.sqlite).
    pub fn rebuild(&self) -> Result<u64> {
        let mut n = 0;
        let root = self.root.clone();
        for home_id in read_dirs(&root)? {
            for camera in read_dirs(&root.join(&home_id))? {
                for y in read_dirs(&root.join(&home_id).join(&camera))? {
                    for m in read_dirs(&root.join(&home_id).join(&camera).join(&y))? {
                        for d in read_dirs(&root.join(&home_id).join(&camera).join(&y).join(&m))? {
                            let day = format!("{y}/{m}/{d}");
                            let dir = root.join(&home_id).join(&camera).join(&day);
                            for e in fs::read_dir(&dir)?.flatten() {
                                let name = e.file_name().to_string_lossy().into_owned();
                                let size = e.metadata().map_or(0, |m| m.len());
                                let Some(p) = Piece::parse_file_name(&home_id, &camera, &day, &name, size) else {
                                    continue;
                                };
                                if self.pieces().has(&p.hash)? {
                                    continue;
                                }
                                let bytes = if p.kind == Kind::Recording {
                                    fs::read(e.path())?
                                } else {
                                    vec![]
                                };
                                let rel = PathBuf::from(&home_id).join(&camera).join(&day).join(&name);
                                self.pieces().index(&p, &rel.to_string_lossy(), &bytes)?;
                                n += 1;
                            }
                        }
                    }
                }
            }
        }
        Ok(n)
    }
}
