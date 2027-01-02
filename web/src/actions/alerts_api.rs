//! HTTP calls for `/api/homes/{home_id}/alerts/*`.

use serde_json::{Value, json};

use crate::adapters::address::uri_part;
use crate::adapters::http;
use crate::models::alerts::{AlertEventItem, AlertEventsResp, AlertsOverview};
use crate::models::res::Res;

fn base(home_id: &str) -> String {
    format!("/api/homes/{}/alerts", uri_part(home_id))
}

pub(crate) async fn load_overview(home_id: &str) -> Res<AlertsOverview> {
    http::read("GET", &base(home_id), None).await
}

pub(crate) async fn load_events(home_id: &str, before_ms: Option<i64>) -> Res<Vec<AlertEventItem>> {
    let url = match before_ms {
        Some(b) => format!("{}/events?before_ms={b}&limit=30", base(home_id)),
        None => format!("{}/events?limit=30", base(home_id)),
    };
    let resp: AlertEventsResp = http::read("GET", &url, None).await?;
    Ok(resp.events)
}

pub(crate) async fn save_rule(home_id: &str, editing_id: Option<&str>, payload: Value) -> Res<String> {
    match editing_id {
        Some(id) => {
            http::ask(
                "PATCH",
                &format!("{}/rules/{}", base(home_id), uri_part(id)),
                Some(payload),
            )
            .await
        }
        None => http::ask("POST", &format!("{}/rules", base(home_id)), Some(payload)).await,
    }
}

pub(crate) async fn delete_rule(home_id: &str, rule_id: &str) -> Res<String> {
    http::ask(
        "DELETE",
        &format!("{}/rules/{}", base(home_id), uri_part(rule_id)),
        None,
    )
    .await
}

pub(crate) async fn set_mode(home_id: &str, mode: &str) -> Res<String> {
    http::ask("PUT", &format!("{}/mode", base(home_id)), Some(json!({ "mode": mode }))).await
}

pub(crate) async fn set_snooze(home_id: &str, scope: &str, rule_id: Option<&str>, duration_secs: u64) -> Res<String> {
    let body = json!({ "scope": scope, "rule_id": rule_id, "duration_secs": duration_secs });
    http::ask("POST", &format!("{}/snooze", base(home_id)), Some(body)).await
}

pub(crate) async fn set_my_prefs(home_id: &str, push_on: bool, email_on: bool) -> Res<String> {
    let body = json!({ "push_on": push_on, "email_on": email_on });
    http::ask("PUT", &format!("{}/my-prefs", base(home_id)), Some(body)).await
}

pub(crate) fn home_cameras(home: Option<&domain::HomeInfo>) -> Vec<(String, String)> {
    home.map_or_default(|h| {
        h.cameras
            .iter()
            .filter(|c| !c.settings.retired && !c.pending)
            .map(|c| (c.id.clone(), c.name.clone()))
            .collect()
    })
}

pub(crate) async fn set_feedback(home_id: &str, event_id: &str, false_alarm: bool) -> Res<String> {
    let url = format!("{}/events/{}/feedback", base(home_id), uri_part(event_id));
    http::ask("POST", &url, Some(json!({ "false_alarm": false_alarm }))).await
}
