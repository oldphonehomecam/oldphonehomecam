//! Say what moved in a picture.

use domain::Sighting;

use crate::adapters::model::run::Model;
use crate::adapters::model::Error;
use crate::models::picture::{Area, Picture};
use crate::services::parts::{moved, parts};
use crate::services::sightings::{best, subject, SURE};

/// What moved in `picture`, at `boxes` (fractions of it).
pub fn look(model: &Model, picture: &Picture, boxes: &[Area]) -> Result<Vec<Sighting>, Error> {
    let (w, h) = (picture.width as f32, picture.height as f32);
    let mut found = vec![];
    for part in parts(boxes, w, h) {
        for (class, sure, b) in model.run(picture, part, SURE)? {
            let area = [b[0] / w, b[1] / h, b[2] / w, b[3] / h].map(|v| v.clamp(0.0, 1.0));
            if let Some(subject) = subject(class).filter(|_| moved(&area, boxes)) {
                found.push(Sighting { subject, sure, area });
            }
        }
    }
    Ok(best(found))
}
