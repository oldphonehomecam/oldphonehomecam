//! A home is known by its certificates.

use rustls::client::danger::ServerCertVerifier;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};

use crate::adapters::files::known_home::Known;
use crate::adapters::socket::pinned::Pinned;

#[test]
fn a_home_is_remembered_and_others_are_not_it() {
    let dir = std::env::temp_dir().join(format!("recorder-trust-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert_eq!(Known::load(&dir, "home"), None);
    let k = Known {
        certificates: vec!["a".into()],
        port: 8767,
    };
    k.save(&dir, "home").unwrap();
    assert_eq!((Known::load(&dir, "home"), Known::load(&dir, "cabin")), (Some(k), None));
    // a spare joined; and a list without the one it knows isn't its home's
    let has = || Known::load(&dir, "home").unwrap().certificates;
    Known::learn(&dir, "home", vec!["a".into(), "b".into()]);
    Known::learn(&dir, "home", vec!["x".into()]);
    assert_eq!(has(), ["a", "b"]);
    let _ = std::fs::remove_dir_all(&dir);

    let check = |p: &Pinned, cert: &[u8]| {
        p.verify_server_cert(
            &CertificateDer::from(cert.to_vec()),
            &[],
            &ServerName::try_from("10.0.0.1").unwrap(),
            &[],
            UnixTime::now(),
        )
        .is_ok()
    };
    let first = Pinned::new(vec![]);
    assert!(check(&first, b"ours"));
    let after = Pinned::new(vec![first.seen.lock().unwrap().clone()]);
    assert!(check(&after, b"ours") && !check(&after, b"theirs"));
}
