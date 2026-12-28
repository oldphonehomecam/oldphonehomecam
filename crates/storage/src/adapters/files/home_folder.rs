//! A home's folder: which home it belongs to, and the folders in it.

use std::fs;
use std::io;
use std::path::Path;

use crate::adapters::error::{Error, Result};

/// The file at the top of a home folder: which home it belongs to.
pub const HOME_FILE: &str = "homecam.json";

/// Claim a folder for home `home_id`: write its `homecam.json`, or check that the one there names
/// the same home (two homes in one folder would mix their recordings).
pub fn claim_folder(root: &Path, home_id: &str) -> Result<()> {
    let f = root.join(HOME_FILE);
    match fs::read(&f) {
        Ok(b) => {
            let v: serde_json::Value =
                serde_json::from_slice(&b).map_err(|e| Error::Corrupt(format!("{}: {e}", f.display())))?;
            match v["id"].as_str() {
                Some(id) if id == home_id => Ok(()),
                id => Err(Error::Corrupt(format!(
                    "{} belongs to home {:?}, not {home_id:?}",
                    root.display(),
                    id.unwrap_or("?")
                ))),
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            fs::create_dir_all(root)?;
            Ok(fs::write(
                f,
                serde_json::json!({ "id": home_id, "name": home_id }).to_string(),
            )?)
        }
        Err(e) => Err(e.into()),
    }
}

pub(crate) fn read_dirs(p: &Path) -> io::Result<Vec<String>> {
    let mut v: Vec<String> = fs::read_dir(p)?
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    Ok(v)
}
