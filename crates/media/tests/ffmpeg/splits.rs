//! The splitter reads what ffmpeg writes.

use media::split;

use crate::ffmpeg;

#[test]
fn splits_an_ffmpeg_fragmented_mp4() {
    let Some(mp4) = ffmpeg(&[
        "-f",
        "lavfi",
        "-i",
        "testsrc=size=320x240:rate=10:duration=6",
        "-pix_fmt",
        "yuv420p",
        "-c:v",
        "libx264",
        "-g",
        "20",
        "-movflags",
        "frag_keyframe+empty_moov+default_base_moof",
        "-f",
        "mp4",
        "-",
    ]) else {
        return;
    };
    let s = split(&mp4).unwrap();
    let t = s.track.unwrap();
    assert_eq!((t.width, t.height), (320, 240));
    assert!(t.codec_string().starts_with("avc1.64"), "{}", t.codec_string());
    assert_eq!(s.fragments.len(), 3);
    for (i, f) in s.fragments.iter().enumerate() {
        assert!(f.key);
        assert_eq!(f.samples, 20);
        assert_eq!(f.start, i as i64 * 2_000_000);
        assert_eq!(f.duration, 2_000_000);
    }
}
