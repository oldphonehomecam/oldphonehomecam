//! The model's file is fetched once, when a camera first wants it, and checked against the hash
//! below, so that every home runs the one that was tested.

use std::io::Read as _;
use std::path::{Path, PathBuf};

use crate::adapters::model::Error;

/// what labels say they were made by
pub const NAME: &str = "yolo26n";

const HASH: &str = "cda08d9440217e243e075ee839f40383c59b3f973e493f9f6c7452922a69436e";

const URL: &str = "https://huggingface.co/onnx-community/yolo26n-ONNX/resolve/a8dc7e14743e1cea8ccd493bd99b4c2827de1acf/onnx/model.onnx";

/// more than it is: 10 MB
const MOST: u64 = 32 << 20;

/// The model's file in `dir`, fetched (from `url`, else where it's published) if it isn't there.
pub fn file(dir: &Path, url: Option<&str>) -> Result<PathBuf, Error> {
    let path = dir.join(format!("{NAME}.onnx"));
    if std::fs::read(&path).is_ok_and(|b| domain::hash(&b) == HASH) {
        return Ok(path);
    }
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let mut bytes = vec![];
    ureq::get(url.unwrap_or(URL))
        .call()?
        .into_body()
        .into_reader()
        .take(MOST)
        .read_to_end(&mut bytes)?;
    if domain::hash(&bytes) != HASH {
        return Err(format!("what came isn't the model ({} bytes)", bytes.len()).into());
    }
    std::fs::create_dir_all(dir)?;
    let part = path.with_extension("part");
    std::fs::write(&part, &bytes)?;
    std::fs::rename(&part, &path)?;
    Ok(path)
}
