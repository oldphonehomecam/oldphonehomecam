//! The model: `YOLO26n` (Ultralytics, AGPL-3.0), which knows 80 everyday things. Its file is
//! fetched once, when a camera first wants it, and checked against the hash below, so that every
//! home runs the one that was tested.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rten::{NodeId, RunOptions, ThreadPool};
use rten_tensor::prelude::*;
use rten_tensor::NdTensor;

use crate::{Area, Picture};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// what labels say they were made by
pub const NAME: &str = "yolo26n";
const HASH: &str = "cda08d9440217e243e075ee839f40383c59b3f973e493f9f6c7452922a69436e";
const URL: &str = "https://huggingface.co/onnx-community/yolo26n-ONNX/resolve/a8dc7e14743e1cea8ccd493bd99b4c2827de1acf/onnx/model.onnx";
/// more than it is: 10 MB
const MOST: u64 = 32 << 20;
/// it looks at squares of this many pixels
const SIDE: usize = 640;

pub struct Model {
    net: rten::Model,
    input: NodeId,
    outputs: [NodeId; 2],
    options: RunOptions,
}

/// The model's file in `dir`, fetched (from `url`, else where it's published) if it isn't there.
pub fn file(dir: &Path, url: Option<&str>) -> Result<PathBuf, Error> {
    let path = dir.join(format!("{NAME}.onnx"));
    if std::fs::read(&path).is_ok_and(|b| domain::hash(&b) == HASH) {
        return Ok(path);
    }
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let mut bytes = vec![];
    ureq::get(url.unwrap_or(URL)).call()?.into_body().into_reader().take(MOST).read_to_end(&mut bytes)?;
    if domain::hash(&bytes) != HASH {
        return Err(format!("what came isn't the model ({} bytes)", bytes.len()).into());
    }
    std::fs::create_dir_all(dir)?;
    let part = path.with_extension("part");
    std::fs::write(&part, &bytes)?;
    std::fs::rename(&part, &path)?;
    Ok(path)
}

impl Model {
    /// On one core: the cameras and the page come first.
    pub fn load(path: &Path) -> Result<Self, Error> {
        let net = rten::Model::load_file(path)?;
        let input = net.node_id("pixel_values")?;
        let outputs = [net.node_id("logits")?, net.node_id("pred_boxes")?];
        let options = RunOptions::default().with_thread_pool(Some(Arc::new(ThreadPool::with_num_threads(1))));
        Ok(Self { net, input, outputs, options })
    }

    /// What it finds in `part` of `picture`, surer than `least`: its class, how sure (0 to 1), and
    /// where in the picture, pixels.
    pub fn run(&self, picture: &Picture, part: Area, least: f32) -> Result<Vec<(usize, f32, Area)>, Error> {
        let (px, scale, [left, top]) = picture.square(part, SIDE);
        let x = NdTensor::from_data([1, 3, SIDE, SIDE], px);
        let [logits, boxes] = self.net.run_n(vec![(self.input, x.view().into())], self.outputs, Some(self.options.clone()))?;
        let logits: NdTensor<f32, 3> = logits.try_into()?;
        let boxes: NdTensor<f32, 3> = boxes.try_into()?;
        let [_, n, classes] = logits.shape();
        let side = SIDE as f32;
        let mut out = vec![];
        for i in 0..n {
            for class in 0..classes {
                let sure = 1.0 / (1.0 + (-logits[[0, i, class]]).exp());
                if sure > least {
                    // the middle and the size, as shares of the square
                    let [cx, cy, w, h] = [0, 1, 2, 3].map(|k| boxes[[0, i, k]] * side);
                    let x = |v: f32| part[0] + (v - left) / scale;
                    let y = |v: f32| part[1] + (v - top) / scale;
                    out.push((class, sure, [x(cx - w / 2.0), y(cy - h / 2.0), x(cx + w / 2.0), y(cy + h / 2.0)]));
                }
            }
        }
        Ok(out)
    }
}
