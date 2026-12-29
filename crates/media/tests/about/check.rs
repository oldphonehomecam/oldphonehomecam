//! What every described video passes: its pictures are the same, every frame decodes, and the tags are
//! there for ffprobe to read.

use media::describe;

use crate::about;
use crate::tools::{pictures, run};

/// Describes the video at `from` into `to`, and checks it.
pub fn check(from: &str, to: &str) {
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
