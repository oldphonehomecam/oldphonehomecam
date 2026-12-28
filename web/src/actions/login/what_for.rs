//! What the person logs in for.

use crate::actions::day::day_times::day_ms;
use crate::adapters::address::{address, hash};
use crate::adapters::{clock, page};
use crate::locales::{fill, w};

/// What the login leads to, read from the address: it opens there afterwards.
pub(crate) fn what_for() -> String {
    let path = page::window().location().pathname().unwrap_or_default();
    if matches!(path.trim_end_matches('/'), "/settings" | "/account") {
        return w().login.to_open_your_settings.into();
    }
    let hash = hash();
    let part = |name: &str| {
        hash.trim_start_matches('#')
            .split('&')
            .find_map(|p| p.strip_prefix(name).and_then(|p| p.strip_prefix('=')).map(String::from))
    };
    let to_day = part("recap").or_else(|| part("day")).and_then(|d| {
        let tz = clock::browser_tz();
        day_ms(&d, &tz).map(|ms| crate::actions::wording::days::day_title(ms, &tz, clock::now_ms(), true))
    });
    match (address(), to_day) {
        (Some(target), _) if target.settings => w().login.to_open_this_cameras_settings.into(),
        (Some(target), _) if target.video.is_some() => w().login.to_see_this_video.into(),
        (Some(_), None) => w().login.to_see_this_camera.into(),
        (Some(_), Some(d)) => fill(w().login.to_see_this_camera_2, &[("value", &d)]),
        (None, Some(d)) => fill(w().login.to_see, &[("value", &d)]),
        (None, None) => w().login.to_see_your_cameras.into(),
    }
}
