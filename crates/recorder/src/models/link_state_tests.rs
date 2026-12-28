//! What Android reads (`HomeLink.kt`, `Stop.kt`).

use protocol::Reason;

use crate::models::link_state::{LinkState, Stopped};

#[test]
fn as_the_app_reads_them() {
    let refused = LinkState::Refused {
        reason: Reason::NotAtHome,
    };
    assert_eq!(
        serde_json::to_string(&refused).unwrap(),
        r#"{"state":"refused","reason":{"code":"not_at_home"}}"#
    );
    let full = Stopped::Storage { detail: "full".into() };
    assert_eq!(
        serde_json::to_string(&full).unwrap(),
        r#"{"code":"storage","detail":"full"}"#
    );
}
