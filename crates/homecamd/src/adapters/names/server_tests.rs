//! Its answers in chunks.

use crate::adapters::names::server::unchunk;

#[test]
fn chunked_bodies_join() {
    assert_eq!(unchunk("2\r\nok\r\n3\r\n!!!\r\n0\r\n\r\n"), "ok!!!");
}
