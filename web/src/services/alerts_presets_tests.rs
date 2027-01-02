use crate::services::alerts_payload::to_payload;
use crate::services::alerts_presets::{PresetId, available_presets, build_preset};

#[test]
fn presets_adapt_to_camera_count_and_cloud_mode() {
    assert_eq!(available_presets(1).len(), 5);
    assert_eq!(available_presets(2).len(), 6);

    let one = vec!["c1".to_string()];
    let two = vec!["c1".to_string(), "c2".to_string()];

    let away_one = build_preset(PresetId::WhileAway, "While away", &one, false);
    assert_eq!(away_one.kind, "movement");
    assert!(away_one.only_when_away);

    let away_two = build_preset(PresetId::WhileAway, "While away", &two, true);
    assert_eq!(away_two.kind, "multi_camera");
    assert_eq!(away_two.multi_mode, "any_k");

    let health_cloud = build_preset(PresetId::CameraHealth, "Health", &two, true);
    assert!(!health_cloud.h_home_offline);
    assert!(health_cloud.h_overheating);

    let health_linked = build_preset(PresetId::CameraHealth, "Health", &two, false);
    assert!(health_linked.h_home_offline);

    for id in available_presets(2) {
        let form = build_preset(id, "Test", &two, false);
        let payload = to_payload(&form).expect("every preset serializes cleanly");
        assert_eq!(payload["name"], "Test");
    }
}
