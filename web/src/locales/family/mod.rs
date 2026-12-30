//! Family sharing management in Settings.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Family {
    pub invite_label: &'static str,
    pub invite_hint: &'static str,
    pub email_placeholder: &'static str,
    pub slot_count: &'static str,
    pub slot_full: &'static str,
    pub limit_reached: &'static str,
    pub self_invite: &'static str,
    pub already_member: &'static str,
    pub already_invited: &'static str,
    pub sent_to: &'static str,
    pub empty: &'static str,
    pub load_failed: &'static str,
    pub can_watch: &'static str,
    pub expires_days: &'static str,
    pub expires_one_day: &'static str,
    pub expires_today: &'static str,
    pub remove_confirm: &'static str,
    pub remove_aria: &'static str,
    pub cancel_aria: &'static str,
    pub keep: &'static str,
    pub removing: &'static str,
    pub removed: &'static str,
    pub remove_failed: &'static str,
    pub cancelling: &'static str,
    pub cancelled: &'static str,
    pub cancel_failed: &'static str,
    pub member_one: &'static str,
    pub member_many: &'static str,
    pub waiting_one: &'static str,
    pub waiting_many: &'static str,
    pub no_one_yet: &'static str,
}
