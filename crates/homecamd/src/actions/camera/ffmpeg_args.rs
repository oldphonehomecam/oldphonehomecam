//! The ffmpeg arguments every run on a camera shares, and the small gray pictures movement is looked for in.

/// Says only what is wrong, reads no keys, and filters on one thread: ffmpeg takes one per core and keeps
/// pictures for each, 500 MB on a big computer where ~130 do the same work.
pub(crate) const QUIET: [&str; 8] = [
    "-hide_banner",
    "-loglevel",
    "warning",
    "-nostdin",
    "-filter_threads",
    "1",
    "-filter_complex_threads",
    "1",
];

/// The filter that makes the pictures movement is looked for in: small and gray, twice a second.
pub(crate) fn look_filter() -> String {
    format!(
        "fps=2,scale={}:{}:flags=fast_bilinear,format=gray",
        detect::W,
        detect::H
    )
}

/// The output of those pictures from the camera's video, raw, to `to`.
pub(crate) fn look_output(to: &[&str]) -> Vec<String> {
    let filter = look_filter();
    ["-map", "0:v:0", "-vf", &filter, "-threads", "1", "-f", "rawvideo"]
        .iter()
        .chain(to)
        .map(ToString::to_string)
        .collect()
}

/// The output of the camera's own video, never opened, as MPEG-TS on stdout.
pub(crate) fn keep_output() -> Vec<String> {
    [
        "-map",
        "0:v:0",
        "-c",
        "copy",
        "-bsf:v",
        "dump_extra=freq=keyframe",
        "-muxdelay",
        "0",
        "-muxpreload",
        "0",
        "-flush_packets",
        "1",
        "-f",
        "mpegts",
        "pipe:1",
    ]
    .map(String::from)
    .to_vec()
}
