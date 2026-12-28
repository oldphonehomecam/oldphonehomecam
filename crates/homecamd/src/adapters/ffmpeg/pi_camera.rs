//! A Raspberry Pi's own camera isn't a device ffmpeg can read: `rpicam-vid` reads it and hands its frames
//! to ffmpeg.

/// `rpicam-vid`'s arguments: plain frames on its output, until it's stopped.
pub(crate) fn pi_camera((w, h): (u32, u32), fps: u32) -> Vec<String> {
    let (w, h, fps) = (w.to_string(), h.to_string(), fps.to_string());
    [
        "--nopreview",
        "--verbose=0",
        "--timeout",
        "0",
        "--codec",
        "yuv420",
        "--width",
        &w,
        "--height",
        &h,
        "--framerate",
        &fps,
        "--flush",
        "--output",
        "-",
    ]
    .map(String::from)
    .to_vec()
}

/// ffmpeg's input arguments for those frames. Their times are when they come: the sensor's clock
/// isn't this computer's, and the difference would add up over days.
pub(crate) fn plain_frames((w, h): (u32, u32), fps: u32) -> Vec<String> {
    let (size, fps) = (format!("{w}x{h}"), fps.to_string());
    [
        "-use_wallclock_as_timestamps",
        "1",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "yuv420p",
        "-video_size",
        &size,
        "-framerate",
        &fps,
        "-i",
        "pipe:0",
    ]
    .map(String::from)
    .to_vec()
}
