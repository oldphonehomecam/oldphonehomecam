//! What the server's answers and links about an account mean.

use crate::models::failure::Failure;
use protocol::Reason;

/// The emailed link's token, from the address's fragment (`#t=…`): browsers send a fragment
/// nowhere, not even to the server, nor in a `Referer`.
pub(crate) fn link_token(hash: &str) -> Option<String> {
    let fragment = hash.strip_prefix('#').unwrap_or(hash);
    fragment
        .split('&')
        .find_map(|pair| pair.strip_prefix("t="))
        .filter(|t| !t.is_empty())
        .map(String::from)
}

/// Adding or removing a passkey takes a login of the last 10 minutes: this one is older.
pub(crate) fn login_too_old(failure: &Failure) -> bool {
    *failure == Failure::Refused(Reason::FreshLoginNeeded)
}

/// Basic client-side check before posting an email address.
pub(crate) fn valid_email(s: &str) -> bool {
    let Some((local, domain)) = s.split_once('@') else {
        return false;
    };
    !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
}
