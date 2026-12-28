//! Builds every recap a home still lacks.

use std::sync::Mutex;

use domain::Kind;
use jiff::tz::TimeZone;
use jiff::Timestamp;
use shared::Error;
use shared::{approvals, recap_marks};
use storage::Store;

use crate::actions::recaps::build_day::build;
use crate::actions::recaps::store_recap::{keep, KEEP_VIDEO_DAYS};
use crate::adapters::files::work_folder::in_work;
use crate::models::recaps::basis::Basis;
use crate::models::recaps::day::Day;

/// One pass over the home's cameras: build the recaps of the last finished days that are new or
/// changed, and drop recap videos past their 90 days. Blocking (runs ffmpeg).
pub fn run_once(store: &Mutex<Store>, home_id: &str, tz: &TimeZone, now: Timestamp) -> Result<(), Error> {
    let today = now.to_zoned(tz.clone()).date();
    let cameras: Vec<_> = {
        let st = store.lock().expect("store lock");
        st.cameras()
            .list(home_id)?
            .into_iter()
            .filter(|c| approvals::approved(&st, &c.id))
            .collect()
    };
    let work_root = store.lock().expect("store lock").root().join("recap-work");
    for camera in &cameras {
        let keep_from = now.as_millisecond() - KEEP_VIDEO_DAYS * 86_400_000;
        store.lock().expect("store lock").pieces().delete_recaps(
            home_id,
            &camera.id,
            Kind::RecapVideo,
            0,
            keep_from,
        )?;
        // every finished day since the camera's first footage, newest first
        let first = {
            let st = store.lock().expect("store lock");
            [Kind::Recording, Kind::Still]
                .iter()
                .filter_map(|k| st.pieces().span(home_id, Some(&camera.id), *k).ok()?.0)
                .min()
        };
        let Some(first) = first else { continue };
        let first = Timestamp::from_millisecond(first)?.to_zoned(tz.clone()).date();
        let mut date = today;
        while date > first {
            date = date.yesterday()?;
            let day = Day::of(date, tz)?;
            let key = recap_marks::recap_key(&camera.id, day.date);
            let basis = {
                let st = store.lock().expect("store lock");
                let now = Basis::of(&st, home_id, &camera.id, &day)?;
                let built: Option<Basis> = st.settings().get(&key)?.and_then(|v| serde_json::from_str(&v).ok());
                if built.is_some_and(|b| !b.grew(&now)) {
                    continue;
                }
                now
            };
            let built = in_work(&work_root, |w| build(store, home_id, &camera.id, &camera.name, &day, w));
            let st = store.lock().expect("store lock");
            match built {
                Ok(Some(b)) => {
                    keep(&st, home_id, &camera.id, &day, &b.picture, b.video.as_deref(), now)?;
                    eprintln!(
                        "homecamd: recap of {} for {}: {}, picture {} KB, video {} KB",
                        camera.name,
                        day.date,
                        b.summary,
                        b.picture.len() / 1024,
                        b.video.as_ref().map_or(0, |v| v.len() / 1024)
                    );
                }
                Ok(None) => {
                    for kind in [Kind::Recap, Kind::RecapVideo] {
                        st.pieces()
                            .delete_recaps(home_id, &camera.id, kind, day.start, day.start + 1)?;
                    }
                }
                Err(e) => {
                    // tried again on the next pass, which is when it might work (a piece arrives)
                    eprintln!("homecamd: recap of {} for {} failed: {e}", camera.name, day.date);
                    continue;
                }
            }
            st.settings().set(&key, &serde_json::to_string(&basis)?)?;
        }
    }
    Ok(())
}
