//! Family invite acceptance in English.

use super::Invite;

pub const WORDS: Invite = Invite {
    card_title: "You're invited to watch a home",
    card_body: "Family members watch live and saved video for free. Log in or make a free account with the email that got this invite.",
    google_helper: "Works for new and existing accounts.",
    or_email: "or use email",
    tab_login: "Log in",
    tab_signup: "New account",
    signup_email_hint: "Use the same email address that got the invite.",
    joining: "Joining the home…",
    joining_detail: "Checking your invite.",
    accepted_title: "You can now watch {home}",
    accepted_detail: "Live and saved video from {home} will appear with your cameras.",
    invalid_title: "This invite link is incomplete",
    invalid_detail: "Open the link from your invite email again.",
    failed_title: "Couldn't accept this invite",
    wrong_or_expired: "You're logged in as {email}. Make sure you use the email that got this invite — or ask for a new one if it expired.",
    wrong_or_expired_plain: "This invite may have expired or was sent to a different email address.",
    switch_account: "Log out and switch account",
    switched_notice: "Logged out. Log in with the email that got this invite.",
    plan_inactive: "This home's cloud plan isn't active right now. Ask the home owner to check their plan.",
    home_gone: "This home isn't here any more.",
    limit_reached: "This home has reached the 20-person limit. Ask the home owner to remove someone first.",
};
