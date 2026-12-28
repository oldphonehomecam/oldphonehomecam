//! What the server's answers and links about an account mean.

use crate::services::account_answers::link_token;

#[test]
fn the_links_token_is_in_its_fragment() {
    assert_eq!(link_token("#t=abc-_123").as_deref(), Some("abc-_123"));
    assert_eq!(link_token("#x=1&t=abc").as_deref(), Some("abc"));
    assert_eq!(link_token(""), None);
    assert_eq!(link_token("#t="), None);
}
