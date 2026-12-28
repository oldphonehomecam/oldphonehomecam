//! A message is answered by its own camera.

use protocol::Reason;
use protocol::{Msg, Say};

use crate::actions::voices::Voices;

#[tokio::test]
async fn only_its_own_camera_answers() {
    let v = Voices::default();
    let sound = protocol::voice::encode(&[0; 160]);
    assert!(v.ask("a", sound.clone(), 70).is_err(), "it never said it can");
    v.joined("a", true);
    assert!(v.ask("a", "?".into(), 70).is_err());
    let (Msg::Say(Say { id, volume, .. }), asked) = v.ask("a", sound.clone(), 200).unwrap() else {
        panic!()
    };
    assert_eq!(volume, 100);
    v.said("b", id, Some(Reason::CantPlay));
    v.said("a", id, None);
    assert_eq!(v.answer(asked).await, Ok(()));
    let (Msg::Say(Say { id, .. }), asked) = v.ask("a", sound, 70).unwrap() else {
        panic!()
    };
    v.said("a", id, Some(Reason::SpeakerFailed));
    assert_eq!(v.answer(asked).await, Err(Reason::SpeakerFailed));
    v.joined("a", false);
    assert!(!v.can("a"));
}
