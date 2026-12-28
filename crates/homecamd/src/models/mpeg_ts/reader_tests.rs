//! Frames come whole, with the camera's time.

use crate::models::mpeg_ts::reader::{Reader, Video, WRAP};
use crate::models::mpeg_ts::written::{frame, tables};

#[test]
fn frames_come_whole_with_the_camera_s_time() {
    let big: Vec<u8> = (0..1000u32).map(|i| i as u8).collect();
    let near_turn = WRAP - 6000;
    let mut all = vec![1, 2, 3];
    all.extend(tables(0x1b));
    all.extend(frame(near_turn, None, &big));
    all.extend(frame(near_turn + 9000 - WRAP, None, b"after the clock turned"));
    all.extend(frame(9000, Some(6000), b"shown later"));
    all.extend(frame(12000, None, b"never finished"));
    for step in [1, 7, 188, all.len()] {
        let (mut r, mut got) = (Reader::default(), vec![]);
        for part in all.chunks(step) {
            r.push(part, |f| got.push((f.data.to_vec(), f.time, f.reordered)));
        }
        assert_eq!(r.video(), Some(Video::H264));
        assert_eq!(got.len(), 3, "in steps of {step}");
        assert_eq!(got[0].0, big);
        assert_eq!(got[1].1 - got[0].1, 100_000, "9000 ticks are 100 ms, over the turn");
        assert_eq!((got[1].2, got[2].2), (false, true));
    }
}

#[test]
fn another_kind_of_video_is_said() {
    let mut r = Reader::default();
    r.push(&tables(0x24), |_| ());
    assert_eq!(r.video(), Some(Video::Other));
}
