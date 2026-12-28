//! Why a login didn't work, in words.

use crate::locales::{fill, w};
use crate::models::login_refusal::LoginRefusal;
use crate::models::refusal::Refusal;

impl LoginRefusal {
    /// The line under the form (`lan`: the home computer answered, not the server). A wait has
    /// its own counting line.
    pub(crate) fn line(self, lan: bool) -> String {
        let after = |left: Option<u32>| match left {
            Some(2) => w().login.login_2_more_wrong_tries_and,
            Some(1) => w().login.login_1_more_wrong_try_and,
            Some(0) => w().login.from_now_on_each_wrong,
            _ => w().login.check_it_and_try_again,
        };
        match self {
            Self::Empty => w().login.type_the_password.into(),
            Self::BadCode => w().login.type_the_6_digit_code.into(),
            Self::EmailNeeded => w().auth.email_needed.into(),
            Self::Suspended => w().auth.suspended.into(),
            Self::PasskeyUnknown => w().auth.passkey_unknown.into(),
            Self::PasskeyFailed => w().auth.passkey_login_failed.into(),
            Self::Wrong { code: false, left } => fill(w().login.that_password_didnt_work, &[("value", &after(left))]),
            Self::Wrong { code: true, left } => {
                let more = if left.is_some_and(|l| l <= 2) {
                    format!(" {}", after(left))
                } else {
                    String::new()
                };
                fill(w().login.that_code_didnt_work_codes, &[("more", &more)])
            }
            Self::Unreachable if lan => w().login.couldnt_reach_the_home_computer.into(),
            Self::Unreachable => w().login.cant_connect_right_now_check.into(),
            Self::Failed if lan => w().login.something_went_wrong_on_the.into(),
            Self::Failed => w().login.something_went_wrong_try_again.into(),
            Self::CodeNeeded | Self::Wait(_) => String::new(),
        }
    }
}

/// "You can try again in 8 s." (minutes, rounded up, from a minute).
pub(crate) fn wait_line(s: u64) -> String {
    let when = if s < 60 {
        fill(w().login.wait_seconds, &[("s", &s)])
    } else {
        fill(w().login.wait_minutes, &[("minutes", &s.div_ceil(60))])
    };
    fill(w().login.too_many_wrong_tries_you, &[("when", &when)])
}

impl Refusal {
    /// The sentence for a refusal nothing more specific fits.
    pub(crate) fn line(&self) -> &'static str {
        match self.status {
            0 => w().login.cant_connect_right_now_check,
            503 => w().auth.email_unavailable,
            _ => w().login.something_went_wrong_try_again,
        }
    }
}
