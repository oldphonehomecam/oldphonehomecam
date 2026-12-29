//! A recording's record written again, with what was seen in its picture.

use domain::{Kind, Piece, Recognition, Recording};
use storage::Store;

use crate::adapters::model::Error;

fn is_deleted(st: &Store, home_id: &str, camera: &str, recording: &str) -> bool {
    st.settings().is_set(&format!("deleted:{home_id}/{camera}/{recording}"))
}

/// The record again, with what was seen: nothing, if the owner deleted it or it changed meanwhile.
pub(crate) fn keep(st: &Store, was: &Recording, recognition: Recognition) -> Result<(), Error> {
    if is_deleted(st, &was.home_id, &was.camera, &was.id)
        || st.recordings().get(&was.home_id, &was.camera, &was.id)?.as_ref() != Some(was)
    {
        return Ok(());
    }
    let p = Recording {
        rev: was.rev + 1,
        recognition: Some(recognition),
        ..was.clone()
    };
    let json = serde_json::to_vec(&p)?;
    st.pieces().put(
        &Piece::new(
            &p.home_id,
            &p.camera,
            Kind::Recording,
            p.start,
            p.end,
            Some(&p.id),
            p.rev,
            &json,
        ),
        &json,
    )?;
    Ok(())
}
