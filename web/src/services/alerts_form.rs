//! Pure conversions from `AlertRuleItem` into `RuleFormState` plus time & toggle helpers.

use serde_json::Value;

use crate::models::alerts::AlertRuleItem;
use crate::models::alerts_form::RuleFormState;
pub(crate) use crate::services::alerts_payload::to_payload;

pub(crate) fn parse_hhmm(s: &str) -> Option<u16> {
    let (h, m) = s.trim().split_once(':')?;
    let (h, m): (u16, u16) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

pub(crate) fn fmt_hhmm(min: u16) -> String {
    format!("{:02}:{:02}", (min / 60).min(23), min % 60)
}

pub(crate) fn toggle_item(list: &mut Vec<String>, id: &str) {
    if let Some(pos) = list.iter().position(|x| x == id) {
        list.remove(pos);
    } else {
        list.push(id.to_string());
    }
}

fn str_list(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .map_or_default(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
}

pub(crate) fn from_rule(r: &AlertRuleItem) -> RuleFormState {
    let t = &r.trigger;
    let sched = r.schedule.as_ref();
    let get_s = |k, d: &str| t.get(k).and_then(Value::as_str).unwrap_or(d).to_string();
    let get_b = |k| t.get(k).and_then(Value::as_bool).unwrap_or(false);
    let get_u = |k, d| t.get(k).and_then(Value::as_u64).unwrap_or(d);
    RuleFormState {
        editing_id: Some(r.id.clone()),
        name: r.name.clone(),
        enabled: r.enabled,
        urgency: r.urgency.clone(),
        kind: get_s("kind", "movement"),
        cameras: str_list(t, "cameras"),
        from_cameras: str_list(t, "from_cameras"),
        to_cameras: str_list(t, "to_cameras"),
        multi_mode: get_s("mode", "any_k"),
        min_cameras: get_u("min_cameras", 2) as u8,
        window_secs: get_u("window_secs", 90) as u32,
        inact_mode: get_s("mode", "window_checkin"),
        silence_hours: get_u("silence_hours", 12) as u16,
        labels: str_list(t, "labels"),
        h_camera_offline: get_b("camera_offline"),
        h_home_offline: get_b("home_offline"),
        h_tamper: get_b("motion_then_offline"),
        h_low_battery: get_b("low_battery"),
        h_overheating: get_b("overheating"),
        h_recovery: get_b("recovery_notice"),
        grace_secs: get_u("grace_secs", 300) as u32,
        tamper_window_secs: get_u("tamper_window_secs", 180) as u32,
        use_schedule: !r.only_when_away && sched.is_some(),
        days: sched.map_or(0b0111_1111, |s| s.days),
        start_hhmm: sched.map_or_else(|| "00:00".into(), |s| fmt_hhmm(s.start_min)),
        end_hhmm: sched.map_or_else(|| "08:00".into(), |s| fmt_hhmm(s.end_min)),
        active_when_away: r.active_when_away,
        only_when_away: r.only_when_away,
        cooldown_secs: r.cooldown_secs,
        recipients: r.recipients.get("kind").and_then(Value::as_str).unwrap_or("all").into(),
        channel_push: r.channel_push,
        channel_email: r.channel_email,
    }
}
