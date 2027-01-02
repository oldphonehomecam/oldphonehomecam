//! Pure JSON payload serializer for `RuleFormState`.

use serde_json::{Value, json};

use crate::models::alerts::AlertSchedule;
use crate::models::alerts_form::RuleFormState;
use crate::services::alerts_form::parse_hhmm;

pub(crate) fn to_payload(f: &RuleFormState) -> Option<Value> {
    let trigger = match f.kind.as_str() {
        "multi_camera" if f.multi_mode == "sequence" => json!({
            "kind": "multi_camera", "mode": "sequence", "from_cameras": f.from_cameras,
            "to_cameras": f.to_cameras, "window_secs": f.window_secs, "labels": f.labels,
        }),
        "multi_camera" => json!({
            "kind": "multi_camera", "mode": "any_k", "cameras": f.cameras,
            "min_cameras": f.min_cameras, "window_secs": f.window_secs, "labels": f.labels,
        }),
        "inactivity" if f.inact_mode == "rolling_silence" => json!({
            "kind": "inactivity", "mode": "rolling_silence", "silence_hours": f.silence_hours,
            "cameras": f.cameras, "labels": f.labels,
        }),
        "inactivity" => json!({
            "kind": "inactivity", "mode": "window_checkin", "cameras": f.cameras, "labels": f.labels,
        }),
        "health" => json!({
            "kind": "health", "cameras": f.cameras, "camera_offline": f.h_camera_offline,
            "home_offline": f.h_home_offline, "motion_then_offline": f.h_tamper,
            "low_battery": f.h_low_battery, "overheating": f.h_overheating,
            "recovery_notice": f.h_recovery, "grace_secs": f.grace_secs,
            "tamper_window_secs": f.tamper_window_secs,
        }),
        _ => json!({ "kind": "movement", "cameras": f.cameras, "labels": f.labels }),
    };
    let schedule = if f.use_schedule && !f.only_when_away {
        let (start_min, end_min) = (parse_hhmm(&f.start_hhmm)?, parse_hhmm(&f.end_hhmm)?);
        Some(AlertSchedule {
            days: f.days,
            start_min,
            end_min,
        })
    } else {
        None
    };
    Some(json!({
        "name": f.name.trim(),
        "enabled": f.enabled,
        "urgency": f.urgency,
        "trigger": trigger,
        "schedule": schedule,
        "active_when_away": f.active_when_away || f.only_when_away,
        "only_when_away": f.only_when_away,
        "cooldown_secs": f.cooldown_secs,
        "recipients": { "kind": f.recipients },
        "channel_push": f.channel_push,
        "channel_email": f.channel_email,
    }))
}
