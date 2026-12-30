//! Linking a home computer by code (`/link`).

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Link {
    pub title: &'static str,
    pub lead: &'static str,
    pub linking_to: &'static str,
    pub code_label: &'static str,
    pub code_placeholder: &'static str,
    pub code_hint: &'static str,
    pub submit: &'static str,
    pub linking: &'static str,
    pub linked_badge: &'static str,
    pub linked_title: &'static str,
    pub linked_detail: &'static str,
    pub enter_code: &'static str,
    pub code_too_short: &'static str,
    pub code_expired: &'static str,
    pub plan_limit: &'static str,
    pub plan_limit_web: &'static str,
    pub open_settings: &'static str,
    pub back_to_cameras: &'static str,
    pub not_cloud_title: &'static str,
    pub not_cloud_detail: &'static str,
    pub link_home: &'static str,
}
