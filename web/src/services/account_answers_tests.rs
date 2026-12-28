//! What the server's answers and links about an account mean.

use crate::services::account_answers::{link_token, logged_in, must_change};
use serde_json::json;

#[test]
fn the_links_token_is_in_its_fragment() {
    assert_eq!(link_token("#t=abc-_123").as_deref(), Some("abc-_123"));
    assert_eq!(link_token("#x=1&t=abc").as_deref(), Some("abc"));
    assert_eq!(link_token(""), None);
    assert_eq!(link_token("#t="), None);
}

#[test]
fn a_reset_of_an_account_with_a_code_doesnt_log_in() {
    assert!(!logged_in(r#"{"authenticated":false}"#));
    assert!(logged_in(r#"{"authenticated":true,"account_id":"u-1"}"#));
    assert!(logged_in(r#"{"logged_out":1}"#), "a change of the temporary password");
}

#[test]
fn only_a_cloud_login_with_the_temporary_password_must_change() {
    assert!(must_change(
        &json!({ "authenticated": true, "must_change_password": true })
    ));
    assert!(!must_change(
        &json!({ "authenticated": true, "must_change_password": false })
    ));
    assert!(!must_change(&json!({ "authenticated": true })));
    assert!(!must_change(&json!({ "lan": true, "must_change_password": true })));
}
