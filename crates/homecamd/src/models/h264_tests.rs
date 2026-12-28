//! Frames come apart where they should.

use crate::models::h264::{has_nal, headers, AuSplitter};

#[test]
fn access_units_split_at_delimiters() {
    let aud = [0, 0, 0, 1, 9, 0xf0];
    let mut s = AuSplitter::default();
    let mut got = vec![];
    let mut stream = vec![];
    for n in 0..3u8 {
        stream.extend_from_slice(&aud);
        stream.extend_from_slice(&[0, 0, 1, 0x65, n]);
    }
    for part in stream.chunks(4) {
        s.push(part, |au| got.push(au.to_vec()));
    }
    assert_eq!(got.len(), 2, "the last one waits for the next delimiter");
    assert!(got[0].starts_with(&aud) && got[0].ends_with(&[0x65, 0]) && got[1].ends_with(&[0x65, 1]));
    assert!(got.iter().all(|au| has_nal(au, 9) && has_nal(au, 5)));
}

#[test]
fn headers_only() {
    let key = [
        &[0, 0, 0, 1, 9, 0xf0][..],
        &[0, 0, 0, 1, 0x67, 1, 2],
        &[0, 0, 1, 0x68, 3],
        &[0, 0, 1, 0x65, 9, 9, 9],
    ]
    .concat();
    assert_eq!(headers(&key), [0, 0, 0, 3, 0x67, 1, 2, 0, 0, 0, 2, 0x68, 3]);
    assert_eq!(headers(b"x"), b"");
}
