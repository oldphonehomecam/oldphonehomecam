//! Checks a described video against ffmpeg, which reads the tags back and decodes the same
//! frames (skipped when ffmpeg is not installed).

mod check;
mod tools;

use media::{describe, About};

use check::check;
use tools::{run, source, Dir};

/// What the test videos say of themselves.
pub fn about() -> About {
    About {
        title: "Kitchen · Mon 21 Dec 2026, 20:15".into(),
        source: "Kitchen".into(),
        home: "Beach house".into(),
        comment: "Filmed by Kitchen.".into(),
        at: 1_797_894_903_000,
        local: "2026-12-21T20:15:03-0300".into(),
    }
}

#[test]
fn a_recording_says_when_and_where() {
    let d = Dir::new("video");
    let (from, to) = (d.file("from.mp4"), d.file("to.mp4"));
    if !source(
        &from,
        &[
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-g",
            "20",
            "-movflags",
            "frag_keyframe+empty_moov+default_base_moof",
        ],
    ) {
        return;
    }
    check(&from, &to);
    // its header has the length now
    let mp4 = std::fs::read(&to).unwrap();
    let at = mp4.windows(4).position(|w| w == b"mehd").unwrap();
    assert_eq!(u64::from_be_bytes(mp4[at + 8..at + 16].try_into().unwrap()), 6000);
    let at = mp4.windows(4).position(|w| w == b"tkhd").unwrap();
    assert_eq!(u32::from_be_bytes(mp4[at + 24..at + 28].try_into().unwrap()), 6000);
}

#[test]
fn a_recap_keeps_its_cover_and_plays() {
    let d = Dir::new("recap");
    let (cover, from, to) = (d.file("cover.jpg"), d.file("from.mp4"), d.file("to.mp4"));
    if !source(&cover, &["-frames:v", "1"]) {
        return;
    }
    // as the recaps are made: the header first, a cover picture
    assert!(source(
        &from,
        &[
            "-i",
            &cover,
            "-map",
            "0:v",
            "-map",
            "1:v",
            "-c:v:0",
            "libx264",
            "-pix_fmt:v:0",
            "yuv420p",
            "-c:v:1",
            "copy",
            "-disposition:v:1",
            "attached_pic",
            "-movflags",
            "+faststart"
        ]
    ));
    check(&from, &to);
    assert_eq!(
        run(
            "ffprobe",
            &[
                "-select_streams",
                "v:1",
                "-show_entries",
                "stream_disposition=attached_pic",
                "-of",
                "csv=p=0",
                &to
            ]
        )
        .unwrap()
        .trim(),
        "1"
    );
}

#[test]
fn what_is_no_video_is_refused() {
    assert!(describe(b"not a video", &about()).is_err());
}
