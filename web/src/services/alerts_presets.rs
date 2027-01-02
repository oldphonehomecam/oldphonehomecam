//! Pure context-aware alert rule presets adapting to camera count and cloud vs linked homes.

use crate::models::alerts_form::RuleFormState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PresetId {
    NightWatch,
    WhileAway,
    MorningCheckin,
    Tamper,
    CameraHealth,
    EntryPath,
}

pub(crate) fn available_presets(camera_count: usize) -> Vec<PresetId> {
    let mut list = vec![
        PresetId::NightWatch,
        PresetId::WhileAway,
        PresetId::MorningCheckin,
        PresetId::Tamper,
        PresetId::CameraHealth,
    ];
    if camera_count >= 2 {
        list.push(PresetId::EntryPath);
    }
    list
}

pub(crate) const fn preset_urgent(id: PresetId) -> bool {
    matches!(
        id,
        PresetId::NightWatch | PresetId::WhileAway | PresetId::Tamper | PresetId::EntryPath
    )
}

pub(crate) fn build_preset(id: PresetId, name: &str, camera_ids: &[String], is_cloud_only: bool) -> RuleFormState {
    let mut f = RuleFormState {
        name: name.into(),
        ..RuleFormState::default()
    };
    let first: Vec<String> = camera_ids.first().cloned().into_iter().collect();
    let second: Vec<String> = camera_ids.get(1).cloned().into_iter().collect();
    match id {
        PresetId::NightWatch => {
            (f.urgency, f.kind, f.use_schedule) = ("urgent".into(), "movement".into(), true);
            (f.start_hhmm, f.end_hhmm, f.active_when_away, f.cooldown_secs) =
                ("23:00".into(), "07:00".into(), true, 180);
        }
        PresetId::WhileAway => {
            f.urgency = "urgent".into();
            f.kind = if camera_ids.len() >= 2 {
                "multi_camera"
            } else {
                "movement"
            }
            .into();
            (f.multi_mode, f.min_cameras, f.window_secs) = ("any_k".into(), 2, 90);
            (f.use_schedule, f.only_when_away, f.active_when_away, f.cooldown_secs) = (false, true, true, 180);
        }
        PresetId::MorningCheckin => {
            (f.urgency, f.kind, f.inact_mode, f.cameras) =
                ("normal".into(), "inactivity".into(), "window_checkin".into(), first);
            (f.use_schedule, f.start_hhmm, f.end_hhmm, f.active_when_away) =
                (true, "06:00".into(), "10:30".into(), false);
        }
        PresetId::Tamper => {
            (f.urgency, f.kind, f.use_schedule, f.active_when_away) = ("urgent".into(), "health".into(), false, false);
            (f.h_camera_offline, f.h_home_offline, f.h_tamper) = (false, false, true);
            (f.h_low_battery, f.h_overheating, f.h_recovery, f.recipients) = (false, false, false, "owner".into());
        }
        PresetId::CameraHealth => {
            (f.urgency, f.kind, f.use_schedule, f.active_when_away) = ("normal".into(), "health".into(), false, false);
            (f.h_camera_offline, f.h_home_offline, f.h_tamper) = (true, !is_cloud_only, false);
            (f.h_low_battery, f.h_overheating, f.h_recovery, f.grace_secs) = (true, true, true, 600);
            f.recipients = "owner".into();
        }
        PresetId::EntryPath => {
            (f.urgency, f.kind, f.multi_mode) = ("urgent".into(), "multi_camera".into(), "sequence".into());
            (f.from_cameras, f.to_cameras, f.window_secs) = (first, second, 60);
            (f.use_schedule, f.active_when_away, f.cooldown_secs) = (false, true, 180);
        }
    }
    f
}
