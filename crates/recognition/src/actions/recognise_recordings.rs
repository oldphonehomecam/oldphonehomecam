//! Look at each new recording's picture, and write its record again with what was seen.

use std::collections::HashSet;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use domain::{Kind, Ms, Piece, Recognition, Recording};
use storage::Store;

use crate::actions::look::look;
use crate::adapters::model::file::{file, NAME};
use crate::adapters::model::run::Model;
use crate::adapters::model::Error;
use crate::config::settings::Settings;
use crate::models::picture::Picture;

/// how often it looks for new recordings
const EVERY: Duration = Duration::from_secs(3);
/// recordings older than this are left as they are
const BACK: Ms = 24 * 3_600_000;

fn now_ms() -> Ms {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as Ms)
}

fn approved(st: &Store, camera: &str) -> bool {
    !camera.starts_with("k-") || st.settings().is_set(&format!("camera_ok:{camera}"))
}

fn is_deleted(st: &Store, home_id: &str, camera: &str, recording: &str) -> bool {
    st.settings().is_set(&format!("deleted:{home_id}/{camera}/{recording}"))
}

/// Finished recordings of the last day that nobody looked at, on cameras that want it.
fn waiting(st: &Store, home_id: &str, unreadable: &HashSet<String>) -> Result<Vec<Recording>, Error> {
    let now = now_ms();
    let mut out = vec![];
    for c in st
        .cameras()
        .list(home_id)?
        .iter()
        .filter(|c| c.settings.recognise && approved(st, &c.id))
    {
        let new = st.recordings().list(home_id, &c.id, now - BACK, now)?;
        out.extend(new.into_iter().filter(|p| {
            p.is_movement()
                && !p.open
                && p.recognition.is_none()
                && p.picture
                    .as_ref()
                    .is_some_and(|h| !unreadable.contains(h) && st.pieces().has(h).unwrap_or(false))
        }));
    }
    // what happened last first
    out.sort_by_key(|p| std::cmp::Reverse(p.start));
    Ok(out)
}

/// The record again, with what was seen: nothing, if the owner deleted it or it changed meanwhile.
fn keep(st: &Store, was: &Recording, recognition: Recognition) -> Result<(), Error> {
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

fn pass(st: &Store, settings: &Settings, models: &Path, unreadable: &mut HashSet<String>) -> Result<(), Error> {
    let waiting = waiting(st, &settings.home_id, unreadable)?;
    if waiting.is_empty() {
        return Ok(());
    }
    // loaded when there's something to see (it takes milliseconds), and let go after
    let model = Model::load(&file(models, settings.model_url.as_deref())?)?;
    for p in waiting {
        let hash = p.picture.clone().unwrap_or_default();
        let picture = st
            .pieces()
            .read(&hash)
            .ok()
            .flatten()
            .ok_or_else(|| "its file is gone".to_string())
            .and_then(|b| Picture::jpeg(&b));
        match picture {
            Ok(picture) => keep(
                st,
                &p,
                Recognition {
                    by: NAME.into(),
                    sightings: look(&model, &picture, &p.boxes)?,
                },
            )?,
            Err(e) => {
                eprintln!("homecamd-recognition: the picture of {}/{}: {e}", p.camera, p.id);
                unreadable.insert(hash);
            }
        }
    }
    Ok(())
}

/// Runs until the program ends.
pub fn recognise_recordings(st: &Store, settings: &Settings) -> ! {
    let mut unreadable = HashSet::new();
    let mut wait = EVERY;
    loop {
        match pass(st, settings, &settings.root.join("models"), &mut unreadable) {
            Ok(()) => wait = EVERY,
            Err(e) => {
                // no internet for the model, say: it needn't ask every 3 seconds
                wait = (wait * 2).min(Duration::from_secs(600));
                eprintln!("homecamd-recognition: {e}; again in {} s", wait.as_secs());
            }
        }
        std::thread::sleep(wait);
    }
}
