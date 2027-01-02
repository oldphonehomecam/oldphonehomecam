//! Alert API data models mirroring `homecam-cloud`'s `/api/homes/{id}/alerts` responses.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AlertSchedule {
    pub days: u8,
    pub start_min: u16,
    pub end_min: u16,
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AlertRuleItem {
    pub id: String,
    pub home_id: String,
    pub name: String,
    pub enabled: bool,
    pub disabled_reason: Option<String>,
    pub urgency: String,
    pub trigger: Value,
    pub schedule: Option<AlertSchedule>,
    pub active_when_away: bool,
    #[serde(default)]
    pub only_when_away: bool,
    pub cooldown_secs: u32,
    pub recipients: Value,
    pub channel_push: bool,
    pub channel_email: bool,
    pub snoozed_until: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct MyAlertPrefs {
    pub push_on: bool,
    pub email_on: bool,
    pub muted_until: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AlertsOverview {
    pub is_owner: bool,
    pub read_only: bool,
    #[serde(default)]
    pub is_cloud_only: bool,
    pub mode: String,
    pub snoozed_until: u64,
    pub rules: Vec<AlertRuleItem>,
    pub my_prefs: MyAlertPrefs,
    #[serde(default)]
    pub my_rule_mutes: HashMap<String, u64>,
    #[serde(default)]
    pub cameras_without_recognition: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AlertEventMatch {
    pub camera_id: String,
    pub camera_name: String,
    pub recording_id: Option<String>,
    pub picture_hash: Option<String>,
    pub started_ms: i64,
    #[serde(default)]
    pub labels: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AlertEventDetails {
    #[serde(default)]
    pub matches: Vec<AlertEventMatch>,
    #[serde(default)]
    pub offline_caveat: Option<String>,
    #[serde(default)]
    pub delayed: bool,
    #[serde(default)]
    pub delayed_count: u32,
    #[serde(default)]
    pub health_kind: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AlertEventItem {
    pub id: String,
    pub home_id: String,
    pub rule_id: Option<String>,
    pub rule_name: String,
    pub trigger_kind: String,
    pub urgency: String,
    pub summary: String,
    pub details: AlertEventDetails,
    pub primary_picture_hash: Option<String>,
    pub fired_at: i64,
    pub false_alarm: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub(crate) struct AlertEventsResp {
    pub events: Vec<AlertEventItem>,
}
