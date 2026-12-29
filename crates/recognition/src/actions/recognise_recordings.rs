//! Look at each new recording's picture, and write its record again with what was seen.

use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

use domain::Recognition;
use storage::Store;

use crate::actions::keep_seen::keep;
use crate::actions::look::look;
use crate::actions::waiting::waiting;
use crate::adapters::model::file::{file, NAME};
use crate::adapters::model::run::Model;
use crate::adapters::model::Error;
use crate::config::settings::Settings;
use crate::models::picture::Picture;

/// how often it looks for new recordings
const EVERY: Duration = Duration::from_secs(3);
/// Looks at each recording that waits, with the model loaded once.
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
