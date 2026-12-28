//! The model: `YOLO26n` (Ultralytics, AGPL-3.0), which knows 80 everyday things.

pub mod file;
pub mod run;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
