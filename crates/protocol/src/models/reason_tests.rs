//! Reasons travel as codes.

use crate::models::message::Msg;
use crate::models::reason::Reason;

#[test]
fn a_code_and_its_details() {
    let reason = Reason::WrongPassword { left: 3 };
    let json = serde_json::to_string(&reason).unwrap();
    assert_eq!(json, r#"{"code":"wrong_password","left":3}"#);
    assert_eq!(serde_json::from_str::<Reason>(&json).unwrap(), reason);
    assert_eq!(
        serde_json::to_string(&Reason::failed("")).unwrap(),
        r#"{"code":"failed"}"#
    );
}

#[test]
fn a_newer_programs_code_is_still_a_refusal() {
    let text = r#"{"t":"error","reason":{"code":"from_the_future","left":3}}"#;
    let reason = Reason::Unknown;
    assert_eq!(Msg::from_json(text), Ok(Msg::Error { reason }));
}

#[test]
fn a_refusal_passed_on_as_an_error_stays_itself() {
    let error: Box<dyn std::error::Error + Send + Sync> = Reason::NoSuchHome.into();
    assert_eq!(Reason::from(error), Reason::NoSuchHome);
    let error: Box<dyn std::error::Error + Send + Sync> = "disk full".into();
    assert_eq!(Reason::from(error), Reason::failed("disk full"));
}
