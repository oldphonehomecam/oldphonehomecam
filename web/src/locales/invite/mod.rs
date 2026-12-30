//! Family invite acceptance (`/invite`).

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Invite {
    pub card_title: &'static str,
    pub card_body: &'static str,
    pub google_helper: &'static str,
    pub or_email: &'static str,
    pub tab_login: &'static str,
    pub tab_signup: &'static str,
    pub signup_email_hint: &'static str,
    pub joining: &'static str,
    pub joining_detail: &'static str,
    pub accepted_title: &'static str,
    pub accepted_detail: &'static str,
    pub invalid_title: &'static str,
    pub invalid_detail: &'static str,
    pub failed_title: &'static str,
    pub wrong_or_expired: &'static str,
    pub wrong_or_expired_plain: &'static str,
    pub switch_account: &'static str,
    pub switched_notice: &'static str,
    pub plan_inactive: &'static str,
    pub home_gone: &'static str,
    pub limit_reached: &'static str,
}
