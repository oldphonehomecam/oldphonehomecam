//! Fragments moved in time.

use crate::services::split_tests::avcc;
use crate::*;

#[test]
fn a_video_from_the_middle_starts_at_zero() {
    let t = Track {
        codec: Codec::Avc { avcc: avcc() },
        width: 1280,
        height: 720,
    };
    let frame = vec![0, 0, 0, 2, 0x65, 0x88];
    let mut file = init_segment(&t);
    // two fragments 390 s into a recording
    for g in 0..2i64 {
        let samples: Vec<Sample<'_>> = (0..10)
            .map(|i| Sample {
                data: &frame,
                time: 390_000_000 + (g * 10 + i) * 100_000,
                duration: 100_000,
                key: i == 0,
            })
            .collect();
        file.extend(fragment(g as u32 + 1, &samples));
    }
    assert_eq!(split(&file).unwrap().fragments[0].start, 390_000_000);
    let s = split(&from_zero(&file).unwrap()).unwrap();
    assert_eq!(
        s.fragments.iter().map(|f| f.start).collect::<Vec<_>>(),
        vec![0, 1_000_000]
    );
}

#[test]
fn rebase_moves_fragments_later() {
    let t = Track {
        codec: Codec::Avc { avcc: avcc() },
        width: 1280,
        height: 720,
    };
    let frame = vec![0, 0, 0, 2, 0x65, 0x88];
    let samples: Vec<Sample<'_>> = (0..30)
        .map(|i| Sample {
            data: &frame,
            time: i * 66_667,
            duration: 66_667,
            key: i == 0,
        })
        .collect();
    let mut file = init_segment(&t);
    file.extend(rebase(&fragment(1, &samples), 600 * u64::from(TIMESCALE)));
    let s = split(&file).unwrap();
    assert_eq!(s.fragments[0].start, 600_000_000);
}
