//! Why a login didn't work.

use crate::models::login_refusal::LoginRefusal;
use crate::models::refusal::Refusal;
use crate::services::login_refusals::{cloud_refusal, email_of};

#[test]
fn reads_cloud_refusals() {
    let of = |status, body: &str, passkey| {
        cloud_refusal(
            &Refusal {
                status,
                body: body.into(),
            },
            passkey,
        )
    };
    assert_eq!(of(401, "email needed", false), LoginRefusal::EmailNeeded);
    assert_eq!(of(401, "email needed", true), LoginRefusal::EmailNeeded);
    assert_eq!(
        of(401, "wrong password: 2 tries left", false),
        LoginRefusal::Wrong {
            code: false,
            left: Some(2)
        }
    );
    assert_eq!(of(401, "code needed", false), LoginRefusal::CodeNeeded);
    assert_eq!(of(429, "too many wrong tries: wait 8 s", true), LoginRefusal::Wait(8));
    assert_eq!(
        of(401, "that passkey isn't known here", true),
        LoginRefusal::PasskeyUnknown
    );
    assert_eq!(
        of(401, "the passkey couldn't be checked", true),
        LoginRefusal::PasskeyFailed
    );
    assert_eq!(of(403, "account suspended", false), LoginRefusal::Suspended);
    assert_eq!(of(403, "choose your own password first", false), LoginRefusal::Failed);
    assert_eq!(of(0, "TypeError", false), LoginRefusal::Unreachable);
    assert_eq!(of(500, "", false), LoginRefusal::Failed);
    assert_eq!(email_of("  Ana@Example.COM "), "ana@example.com");
}

#[test]
fn reads_refusals() {
    assert_eq!(
        LoginRefusal::of("wrong password: 3 tries left"),
        LoginRefusal::Wrong {
            code: false,
            left: Some(3)
        }
    );
    assert_eq!(
        LoginRefusal::of("wrong password or code"),
        LoginRefusal::Wrong {
            code: false,
            left: None
        }
    );
    assert_eq!(
        LoginRefusal::of("wrong code: 0 tries left"),
        LoginRefusal::Wrong {
            code: true,
            left: Some(0)
        }
    );
    assert_eq!(LoginRefusal::of("code needed"), LoginRefusal::CodeNeeded);
    assert_eq!(
        LoginRefusal::of("too many wrong tries: wait 8 s"),
        LoginRefusal::Wait(8)
    );
    assert_eq!(LoginRefusal::of("disconnected"), LoginRefusal::Unreachable);
    assert_eq!(LoginRefusal::of("HTTP 500"), LoginRefusal::Failed);
    assert_eq!(
        LoginRefusal::Wrong {
            code: false,
            left: Some(2)
        }
        .line(false),
        "⚠ That password didn't work. 2 more wrong tries and you'll have to wait."
    );
    assert_eq!(
        LoginRefusal::Wrong {
            code: false,
            left: Some(0)
        }
        .line(false),
        "⚠ That password didn't work. From now on, each wrong try makes you wait a little longer."
    );
}
