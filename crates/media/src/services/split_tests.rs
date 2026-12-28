//! What is written is read back the same.

use crate::*;

pub(crate) fn avcc() -> Vec<u8> {
    // High profile, level 4.0, one tiny SPS and PPS (not decodable; enough for the boxes)
    vec![
        1, 0x64, 0x00, 0x28, 0xff, 0xe1, 0, 4, 0x67, 0x64, 0, 0x28, 1, 0, 2, 0x68, 0xee,
    ]
}

#[test]
fn written_fragments_split_back_with_times() {
    let t = Track {
        codec: Codec::Avc { avcc: avcc() },
        width: 1280,
        height: 720,
    };
    assert_eq!(t.codec_string(), "avc1.640028");
    let mut file = init_segment(&t);
    let frame = vec![0, 0, 0, 2, 0x65, 0x88];
    for g in 0..3 {
        let samples: Vec<Sample<'_>> = (0..30)
            .map(|i| Sample {
                data: &frame,
                time: (g * 30 + i) * 66_667,
                duration: 66_667,
                key: i == 0,
            })
            .collect();
        file.extend(fragment(g as u32 + 1, &samples));
    }
    let s = split(&file).unwrap();
    assert_eq!(s.track, Some(t));
    assert_eq!(s.fragments.len(), 3);
    assert_eq!(
        (
            s.fragments[1].start,
            s.fragments[1].duration,
            s.fragments[1].samples,
            s.fragments[1].key
        ),
        (30 * 66_667, 30 * 66_667, 30, true)
    );
    let mut again = s.init.clone();
    for f in &s.fragments {
        again.extend_from_slice(&f.bytes);
    }
    assert_eq!(again, file);
}
