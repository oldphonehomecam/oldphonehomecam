//! Recaps asked for by hand: one made elsewhere, one to try out.

use std::fs;
use std::path::Path;
use std::sync::Mutex;

use jiff::Timestamp;
use shared::Error;
use shared::{home_time, recap_marks};
use storage::Store;

use crate::actions::recaps::build_day::build;
use crate::actions::recaps::store_recap::keep;
use crate::adapters::files::work_folder::in_work;
use crate::models::recaps::basis::Basis;
use crate::models::recaps::day::Day;

/// Add a recap made elsewhere (`recap.jpg`, and `recap.mp4` if there is one, in `dir`) for a day
/// from before the store had footage. The day counts as built from what the store has of it now, so the home computer's
/// pass leaves it alone until more footage arrives.
pub fn add(store: &Mutex<Store>, home_id: &str, camera: &str, date: &str, tz: &str, dir: &Path) -> Result<(), Error> {
    let day = Day::of(date.parse()?, &home_time::zone(tz))?;
    let picture = fs::read(dir.join("recap.jpg"))?;
    let video = fs::read(dir.join("recap.mp4")).ok();
    let mut st = store.lock().expect("store lock");
    if st.camera(home_id, camera)?.is_none() {
        return Err(format!("no camera {camera} in home {home_id}").into());
    }
    keep(
        &mut st,
        home_id,
        camera,
        &day,
        &picture,
        video.as_deref(),
        Timestamp::now(),
    )?;
    let basis = Basis::of(&st, home_id, camera, &day)?;
    st.set(
        &recap_marks::recap_key(camera, day.date),
        &serde_json::to_string(&basis)?,
    )?;
    eprintln!(
        "homecamd: recap of {camera} for {date} added: picture {} KB, video {} KB",
        picture.len() / 1024,
        video.map_or(0, |v| v.len() / 1024)
    );
    Ok(())
}

/// Build one day's recap into files, without touching the store's recaps (for trying it out).
pub fn to_files(
    store: &Mutex<Store>,
    home_id: &str,
    camera: &str,
    date: &str,
    tz: &str,
    out: &Path,
) -> Result<(), Error> {
    let day = Day::of(date.parse()?, &home_time::zone(tz))?;
    let label = store
        .lock()
        .expect("store lock")
        .camera(home_id, camera)?
        .map_or_else(|| camera.to_string(), |c| c.name);
    let b = in_work(&out.join("work"), |w| build(store, home_id, camera, &label, &day, w))?
        .ok_or("nothing recorded that day")?;
    fs::write(out.join("recap.jpg"), &b.picture)?;
    if let Some(v) = &b.video {
        fs::write(out.join("recap.mp4"), v)?;
    }
    eprintln!(
        "homecamd: recap {}: picture {} KB, video {} KB",
        b.summary,
        b.picture.len() / 1024,
        b.video.map_or(0, |v| v.len() / 1024)
    );
    Ok(())
}
