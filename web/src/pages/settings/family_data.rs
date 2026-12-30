//! Data types, validation, summary, and expiry text for family sharing.

use crate::adapters::clock;
use crate::locales::{fill, w};
use crate::services::account_answers::valid_email;
use serde::Deserialize;

pub(crate) const MAX_FAMILY: usize = 20;

#[derive(Clone, Deserialize, PartialEq, Eq)]
pub(crate) struct MemberEntry {
    #[serde(alias = "account_id")]
    pub(crate) id: String,
    pub(crate) email: String,
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
pub(crate) struct InviteEntry {
    pub(crate) id: String,
    pub(crate) email: String,
    #[serde(default)]
    pub(crate) expires_at: u64,
}

#[derive(Clone, Default, Deserialize)]
pub(crate) struct FamilyList {
    pub(crate) members: Vec<MemberEntry>,
    pub(crate) invites: Vec<InviteEntry>,
}

pub(crate) fn summary_line(list: &FamilyList) -> String {
    let (f, m, i) = (&w().family, list.members.len(), list.invites.len());
    let mut parts = Vec::new();
    match m {
        0 => {}
        1 => parts.push(f.member_one.to_string()),
        _ => parts.push(fill(f.member_many, &[("n", &m)])),
    }
    match i {
        0 => {}
        1 => parts.push(f.waiting_one.to_string()),
        _ => parts.push(fill(f.waiting_many, &[("n", &i)])),
    }
    if parts.is_empty() {
        f.no_one_yet.into()
    } else {
        parts.join(" · ")
    }
}

pub(crate) fn expires_label(expires_at: u64) -> String {
    if expires_at == 0 {
        return String::new();
    }
    let now_secs = (clock::now_ms() / 1000).max(0) as u64;
    match expires_at.saturating_sub(now_secs) / 86_400 {
        0 => w().family.expires_today.into(),
        1 => w().family.expires_one_day.into(),
        days => fill(w().family.expires_days, &[("days", &days)]),
    }
}

pub(crate) fn check_invite(addr: &str, own_email: &str, list: &FamilyList) -> Option<String> {
    let f = &w().family;
    if list.members.len() + list.invites.len() >= MAX_FAMILY {
        return Some(f.limit_reached.into());
    }
    if addr.is_empty() {
        return Some(w().auth.email_needed.into());
    }
    if !valid_email(addr) {
        return Some(w().auth.email_invalid.into());
    }
    if !own_email.is_empty() && addr.eq_ignore_ascii_case(own_email) {
        return Some(f.self_invite.into());
    }
    if list.members.iter().any(|m| m.email.eq_ignore_ascii_case(addr)) {
        return Some(fill(f.already_member, &[("email", &addr)]));
    }
    list.invites
        .iter()
        .any(|i| i.email.eq_ignore_ascii_case(addr))
        .then(|| fill(f.already_invited, &[("email", &addr)]))
}
