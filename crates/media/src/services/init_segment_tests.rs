//! Init segments, tagged and of each codec.

use crate::services::split_tests::avcc;
use crate::*;

#[test]
fn tagged_inits_differ_and_still_parse() {
    let t = Track {
        codec: Codec::Avc { avcc: avcc() },
        width: 1280,
        height: 720,
    };
    let init = init_segment(&t);
    let (a, b) = (tag_init(&init, "p1"), tag_init(&init, "p2"));
    assert_ne!(a, b);
    assert_eq!(split(&a).unwrap().track, Some(t));
}

#[test]
fn av1_and_vp9_configs_round_trip_their_codec_strings() {
    for codec in [
        Codec::Vp9 {
            codec: "vp09.00.40.08".into(),
        },
        Codec::Av1 {
            codec: "av01.0.08M.08".into(),
            av1c: None,
        },
    ] {
        let t = Track {
            codec,
            width: 640,
            height: 360,
        };
        let s = split(&init_segment(&t)).unwrap();
        assert_eq!(s.track.unwrap().codec_string(), t.codec_string());
    }
}
