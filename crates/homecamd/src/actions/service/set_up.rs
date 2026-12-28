//! What the installer does on Windows as administrator, and its undoing.

use std::path::Path;

use crate::adapters::windows::access::{only_the_home, way_in};
use crate::adapters::windows::services;
use crate::config::service::settings::{folder, new_settings, settings};

/// Settings for a new home with its video in `store` (an old home keeps its own), who may read them, the way
/// in, and the service, started.
pub(crate) fn set_up(store: &Path) -> Result<(), String> {
    let dir = folder();
    let file = dir.join("homecam.env");
    std::fs::create_dir_all(dir.join("logs")).map_err(|e| format!("{}: {e}", dir.display()))?;
    only_the_home(&dir)?;
    let new = !file.exists();
    if new {
        std::fs::write(&file, new_settings(store)).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    let kept = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let store = settings(&kept)
        .get("STORE_DIR")
        .cloned()
        .ok_or("the settings don't say where the video is")?;
    let store = Path::new(&store);
    let old = std::fs::read_dir(store).is_ok_and(|mut d| d.next().is_some());
    std::fs::create_dir_all(store).map_err(|e| format!("{}: {e}", store.display()))?;
    // a folder with something in it keeps its permissions: it's an old home's, or not ours
    if !old {
        only_the_home(store)?;
    } else if new && !store.join("homecam.json").exists() {
        let _ = std::fs::remove_file(&file);
        return Err(format!(
            "{} has other things in it: choose an empty folder for the video",
            store.display()
        ));
    }
    way_in(true)?;
    services::install()
}

/// The service and the way in are gone; the settings and the video stay.
pub(crate) fn take_down() -> Result<(), String> {
    services::remove()?;
    way_in(false)
}
