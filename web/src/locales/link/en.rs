//! Linking a home computer in English.

use super::Link;

pub const WORDS: Link = Link {
    title: "Link a home computer",
    lead: "Enter the 8-character code shown on your home computer.",
    linking_to: "Linking to {email}",
    code_label: "Code",
    code_placeholder: "WXYZ-2345",
    code_hint: "Codes last 10 minutes. Need a new one? Run {cmd} on the home computer.",
    submit: "Link this home",
    linking: "Linking…",
    linked_badge: "Linked",
    linked_title: "{home} is linked",
    linked_detail: "You can watch your cameras away from home Wi-Fi now.",
    enter_code: "⚠ Enter the 8-character code from your home computer.",
    code_too_short: "⚠ That code looks too short. It should have 8 letters and numbers (like WXYZ-2345).",
    code_expired: "⚠ That code didn't work or has expired. Check the letters, or run ./install.sh link again for a new code.",
    plan_limit: "⚠ This account can't link another home right now.",
    plan_limit_web: "⚠ This account can't link another home right now. Check your plan in Settings.",
    open_settings: "Open Settings",
    back_to_cameras: "Back to your cameras",
    not_cloud_title: "Link from your account page",
    not_cloud_detail: "Open the link address printed by {cmd} to connect this home computer.",
    link_home: "Link a home computer",
};
