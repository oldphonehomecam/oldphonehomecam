//! Cloud sign-up (`/signup`, `/signup/done`) and billing portal button.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Billing {
    pub title: &'static str,
    pub lead: &'static str,
    pub mode_label: &'static str,
    pub mode_cloud: &'static str,
    pub mode_cloud_hint: &'static str,
    pub mode_linked: &'static str,
    pub mode_linked_hint: &'static str,
    pub interval_label: &'static str,
    pub monthly: &'static str,
    pub yearly: &'static str,
    pub email_label: &'static str,
    pub email_needed: &'static str,
    pub trial_note: &'static str,
    pub go: &'static str,
    pub opening: &'static str,
    pub done_trial: &'static str,
    pub done_paid: &'static str,
    pub done_detail: &'static str,
    pub manage_billing: &'static str,
    pub manage_billing_hint: &'static str,
}
