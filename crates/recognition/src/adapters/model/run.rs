//! The model at work on a part of a picture.

use std::path::Path;
use std::sync::Arc;

use rten::{NodeId, RunOptions, ThreadPool};
use rten_tensor::prelude::*;
use rten_tensor::NdTensor;

use crate::adapters::model::Error;
use crate::{Area, Picture};

/// it looks at squares of this many pixels
const SIDE: usize = 640;

pub struct Model {
    net: rten::Model,
    input: NodeId,
    outputs: [NodeId; 2],
    options: RunOptions,
}

impl Model {
    /// On one core: the cameras and the page come first.
    pub fn load(path: &Path) -> Result<Self, Error> {
        let net = rten::Model::load_file(path)?;
        let input = net.node_id("pixel_values")?;
        let outputs = [net.node_id("logits")?, net.node_id("pred_boxes")?];
        let options = RunOptions::default().with_thread_pool(Some(Arc::new(ThreadPool::with_num_threads(1))));
        Ok(Self {
            net,
            input,
            outputs,
            options,
        })
    }

    /// What it finds in `part` of `picture`, surer than `least`: its class, how sure (0 to 1), and
    /// where in the picture, pixels.
    pub fn run(&self, picture: &Picture, part: Area, least: f32) -> Result<Vec<(usize, f32, Area)>, Error> {
        let (px, scale, [left, top]) = picture.square(part, SIDE);
        let x = NdTensor::from_data([1, 3, SIDE, SIDE], px);
        let [logits, boxes] = self.net.run_n(
            vec![(self.input, x.view().into())],
            self.outputs,
            Some(self.options.clone()),
        )?;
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
                    out.push((
                        class,
                        sure,
                        [x(cx - w / 2.0), y(cy - h / 2.0), x(cx + w / 2.0), y(cy + h / 2.0)],
                    ));
                }
            }
        }
        Ok(out)
    }
}
