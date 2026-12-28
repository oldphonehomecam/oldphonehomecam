//! What a page is told, and what only the log is.

use protocol::Reason;

use crate::adapters::refusal::Refusal;

#[test]
fn a_reason_keeps_its_code_and_an_error_stays_here() {
    let refused = Refusal::from(Reason::NoSuchHome);
    assert_eq!((refused.status().as_u16(), refused.0), (404, Reason::NoSuchHome));
    let broken = Refusal::from("the disk is full");
    assert_eq!((broken.status().as_u16(), broken.0), (500, Reason::failed("")));
}
