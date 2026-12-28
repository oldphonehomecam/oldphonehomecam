//! One message plays at a time.

use std::time::Duration;

use protocol::voice::BUSY;
use protocol::{Msg, Said};

use crate::adapters::speaker::Heard;
use crate::models::voice::Voice;

#[test]
fn one_at_a_time() {
    let h = Heard::new(true);
    let say = |id| {
        h.hear(
            id,
            Voice {
                volume: 70,
                pcm: vec![id as i16],
            },
        );
    };
    assert!(h.next(Duration::ZERO).is_none());
    say(1);
    assert_eq!(h.next(Duration::ZERO).unwrap().pcm, [1]);
    h.answer(None);
    say(2);
    let busy = Msg::Said(Said {
        id: 2,
        error: Some(BUSY.into()),
    });
    assert_eq!(h.answers(), [Msg::Said(Said { id: 1, error: None }), busy]);
    // the first is over
    assert!(h.next(Duration::ZERO).is_none());
    say(3);
    assert_eq!(h.next(Duration::ZERO).unwrap().pcm, [3]);
    h.answer(Some("no speaker".into()));
    // said once
    h.answer(None);
    assert_eq!(
        h.answers(),
        [Msg::Said(Said {
            id: 3,
            error: Some("no speaker".into())
        })]
    );
}
