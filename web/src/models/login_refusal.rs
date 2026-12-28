//! Why a login didn't work.

/// Why a try didn't get in, read from the server's or the home computer's answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum LoginRefusal {
    /// nothing typed (caught here, nothing sent)
    Empty,
    /// not a 6-digit code (caught here)
    BadCode,
    /// the server has several accounts and no email was given
    EmailNeeded,
    /// the account may not log in
    Suspended,
    /// a passkey the server doesn't know
    PasskeyUnknown,
    /// a passkey that couldn't be used or checked
    PasskeyFailed,
    /// the password or (`code`) the code; `left`: wrong tries before waits start, when known
    Wrong { code: bool, left: Option<u32> },
    /// the password is right and two-step login is on
    CodeNeeded,
    /// wait this many seconds
    Wait(u64),
    /// no answer
    Unreachable,
    /// an answer that isn't one of the above
    Failed,
}
