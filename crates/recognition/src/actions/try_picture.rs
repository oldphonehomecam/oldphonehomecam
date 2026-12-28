//! What the model sees in one picture, to try it.

use std::path::Path;

use crate::actions::look::look;
use crate::adapters::model::file::file;
use crate::adapters::model::run::Model;
use crate::adapters::model::Error;
use crate::models::picture::Picture;

/// Prints it. `areas`: where something moved, each as `x0,y0,x1,y1`; none: all of it.
pub fn try_picture(models: &Path, model_url: Option<&str>, picture: &Path, areas: &[String]) -> Result<(), Error> {
    let model = Model::load(&file(models, model_url)?)?;
    let picture = Picture::jpeg(&std::fs::read(picture)?)?;
    let mut boxes = vec![];
    for a in areas {
        let v = a.split(',').map(str::parse).collect::<Result<Vec<f32>, _>>()?;
        boxes.push(<[f32; 4]>::try_from(v).map_err(|_| "four numbers")?);
    }
    if boxes.is_empty() {
        boxes.push([0.0, 0.0, 1.0, 1.0]);
    }
    println!("{}", serde_json::to_string(&look(&model, &picture, &boxes)?)?);
    Ok(())
}
