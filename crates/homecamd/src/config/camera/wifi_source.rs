//! A ready-made camera's file, as the home computer writes it.

use std::path::Path;

use crate::models::rtsp::source::Source;

impl Source {
    pub fn load(file: &Path) -> Result<Self, String> {
        let s = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        serde_json::from_slice(&s).map_err(|e| format!("{}: {e}", file.display()))
    }
}
