//! What this device does as a camera, in words.

use crate::locales::{fill, w};
use domain::Between;

/// Names to tap: where cameras mostly stand.
pub(crate) fn name_ideas() -> [&'static str; 5] {
    [
        w().camera_page.front_door,
        w().camera_page.kitchen,
        w().camera_page.living_room,
        w().camera_page.bedroom,
        w().camera_page.garden,
    ]
}

pub(crate) fn mb(b: u64) -> String {
    let tenths = (b as f64 / 1e6 * 10.0).round() as u64;
    let whole = crate::locales::whole(tenths / 10);
    fill(
        w().camera_page.queue_mb,
        &[("size", &format!("{whole}{}{}", w().dates.decimal_sep, tenths % 10))],
    )
}

/// "It keeps a video when something moves, and a picture every minute.": as the owner set it.
pub(crate) fn keeps_words(b: Between) -> String {
    match b {
        Between::Nothing => w().camera_page.keeps_motion.into(),
        Between::Pictures { every_s: 60 } => w().camera_page.keeps_minute.into(),
        Between::Pictures { every_s } if every_s > 0 && every_s % 60 == 0 => {
            let n = every_s / 60;
            let template = if crate::locales::lang().one(i64::from(n)) {
                w().camera_page.keeps_minutes_one
            } else {
                w().camera_page.keeps_minutes_other
            };
            fill(template, &[("n", &n)])
        }
        Between::Pictures { every_s: n } => {
            let template = if crate::locales::lang().one(i64::from(n)) {
                w().camera_page.keeps_seconds_one
            } else {
                w().camera_page.keeps_seconds_other
            };
            fill(template, &[("n", &n)])
        }
        Between::Video { .. } => w().camera_page.keeps_low.into(),
    }
}

/// "Battery 80%, charging", "Battery 15%", plus "hot".
pub(crate) fn power_words(p: domain::Power) -> String {
    let mut v = vec![];
    match (p.battery, p.charging) {
        (Some(b), Some(true)) => v.push(fill(w().camera_page.battery_charging, &[("b", &b)])),
        (Some(b), _) => v.push(fill(w().camera_page.battery, &[("b", &b)])),
        (None, Some(true)) => v.push(w().camera_page.charging.into()),
        (None, Some(false)) => v.push(w().camera_page.on_battery.into()),
        (None, None) => {}
    }
    if p.hot {
        v.push(
            if v.is_empty() {
                w().camera_page.power_hot
            } else {
                w().camera_trouble.hot
            }
            .into(),
        );
    }
    if p.saver {
        v.push(
            if v.is_empty() {
                w().camera_page.power_saver
            } else {
                w().camera_trouble.lower_quality_to_save_power
            }
            .into(),
        );
    }
    v.join(w().shared.list_separator)
}
