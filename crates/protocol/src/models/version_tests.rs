use crate::*;

#[test]
fn a_program_of_another_version_is_told_apart() {
    let old = r#"{"t":"hello","role":"camera","version":2,"codecs":[]}"#;
    assert!(Msg::from_json(old).is_err() && other_version(old));
    let now = Msg::Hello {
        role: Role::Viewer,
        version: VERSION,
        home_id: String::new(),
        camera: None,
        name: None,
        codecs: vec![],
        key: None,
        fresh: false,
        talks: false,
    };
    assert!(!other_version(&now.to_json()) && !other_version(r#"{"t":"want","hashes":[]}"#));
}
