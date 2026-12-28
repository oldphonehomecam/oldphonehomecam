//! Why a login didn't work.

use crate::models::failure::Failure;
use crate::models::login_refusal::LoginRefusal;
use crate::services::login_refusals::email_of;
use protocol::Reason;

#[test]
fn reads_refusals() {
    let of = |reason| LoginRefusal::from(&Failure::Refused(reason));
    assert_eq!(of(Reason::EmailNeeded), LoginRefusal::EmailNeeded);
    assert_eq!(
        of(Reason::WrongPassword { left: 2 }),
        LoginRefusal::Wrong { code: false, left: 2 }
    );
    assert_eq!(
        of(Reason::WrongCode { left: 0 }),
        LoginRefusal::Wrong { code: true, left: 0 }
    );
    assert_eq!(of(Reason::CodeNeeded), LoginRefusal::CodeNeeded);
    assert_eq!(of(Reason::Wait { seconds: 8 }), LoginRefusal::Wait(8));
    assert_eq!(of(Reason::PasskeyUnknown), LoginRefusal::PasskeyUnknown);
    assert_eq!(of(Reason::PasskeyFailed), LoginRefusal::PasskeyFailed);
    assert_eq!(of(Reason::Suspended), LoginRefusal::Suspended);
    assert_eq!(of(Reason::OwnPasswordNeeded), LoginRefusal::Failed);
    assert_eq!(LoginRefusal::from(&Failure::Unreachable), LoginRefusal::Unreachable);
    assert_eq!(LoginRefusal::from(&Failure::Http(500)), LoginRefusal::Failed);
}

#[test]
fn says_what_a_wrong_try_costs() {
    assert_eq!(
        LoginRefusal::Wrong { code: false, left: 2 }.line(false),
        "⚠ That password didn't work. 2 more wrong tries and you'll have to wait."
    );
    assert_eq!(
        LoginRefusal::Wrong { code: false, left: 0 }.line(false),
        "⚠ That password didn't work. From now on, each wrong try makes you wait a little longer."
    );
}

#[test]
fn keeps_an_email_address_as_the_server_does() {
    assert_eq!(email_of("  Ana@Example.COM "), "ana@example.com");
}
