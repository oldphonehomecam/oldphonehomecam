//! Checks a described video against ffmpeg, which reads the tags back and decodes the same
//! frames (skipped when ffmpeg is not installed).
use std::path::PathBuf;
use std::process::Command;

use media::{describe, About};

fn run(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(["-v", "error"]).args(args).output().ok()?;
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && err.is_empty(), "{program} {args:?}: {err}");
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// A folder of this test's own, removed at the end.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("homecam-about-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        Self(d)
    }
    fn file(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn about() -> About {
    About {
        title: "Kitchen · Mon 21 Dec 2026, 20:15".into(),
        source: "Kitchen".into(),
        home: "Beach house".into(),
        comment: "Filmed by Kitchen.".into(),
        at: 1_797_894_903_000,
        local: "2026-12-21T20:15:03-0300".into(),
    }
}

/// Every stream's packets, by hash.
fn pictures(file: &str) -> String {
    run(
        "ffmpeg",
        &[
            "-nostdin",
            "-i",
            file,
            "-map",
            "0",
            "-c",
            "copy",
            "-f",
            "streamhash",
            "-",
        ],
    )
    .unwrap()
}

fn check(from: &str, to: &str) {
    let once = describe(&std::fs::read(from).unwrap(), &about()).unwrap();
    // again: replaced, not added twice
    let twice = describe(&once, &about()).unwrap();
    assert!(once == twice);
    std::fs::write(to, &once).unwrap();
    assert_eq!(pictures(from), pictures(to));
    // every frame decodes, from where the file says it is
    run("ffmpeg", &["-nostdin", "-i", to, "-map", "0", "-f", "null", "-"]);
    let said = run(
        "ffprobe",
        &[
            "-show_entries",
            "format_tags:stream_tags=creation_time",
            "-of",
            "default=nw=1",
            to,
        ],
    )
    .unwrap();
    for want in [
        "title=Kitchen · Mon 21 Dec 2026, 20:15",
        "artist=Kitchen",
        "album=Beach house",
        "comment=Filmed by Kitchen.",
        "date=2026-12-21T20:15:03-0300",
        "encoder=Old Phone Home Cam",
        "com.apple.quicktime.creationdate=2026-12-21T20:15:03-0300",
        "creation_time=2026-12-21T23:15:03.000000Z",
    ] {
        assert!(said.contains(want), "no {want} in {said}");
    }
}

fn source(to: &str, more: &[&str]) -> bool {
    let mut args = vec![
        "-nostdin",
        "-y",
        "-f",
        "lavfi",
        "-i",
        "testsrc=size=320x240:rate=10:duration=6",
    ];
    args.extend(more);
    args.push(to);
    run("ffmpeg", &args).is_some()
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
