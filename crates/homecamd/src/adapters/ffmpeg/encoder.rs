//! The H.264 encoder that works on this computer.

use std::path::Path;
use std::process::{Command, Stdio};

use crate::config::camera::encoder_and_speaker::{encoder_preset, software_only};
use crate::models::h264::{has_nal, AuSplitter};

/// The H.264 encoder: ffmpeg's arguments before the input, the filter that hands frames to
/// it, and its own arguments.
pub(crate) struct Encoder {
    pub(crate) hw: Vec<String>,
    pub(crate) upload: &'static str,
    pub(crate) args: Vec<String>,
}

/// Whether ffmpeg's `h264_v4l2m2m` (a Raspberry Pi 4's encoder, and older ones') makes what a recording
/// needs: every frame, a keyframe every 2 s, and the headers with the first. Some systems list it
/// and it fails, or never answers.
pub(crate) fn v4l2_works(ffmpeg: &str) -> bool {
    let out = Command::new("timeout")
        .args([
            "15",
            ffmpeg,
            "-hide_banner",
            "-loglevel",
            "error",
            "-nostdin",
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=1280x720:rate=15",
        ])
        .args([
            "-frames:v",
            "60",
            "-vf",
            "format=yuv420p",
            "-c:v",
            "h264_v4l2m2m",
            "-b:v",
            "2500000",
            "-g",
            "30",
            "-bf",
            "0",
        ])
        .args(["-bsf:v", "h264_metadata=aud=insert", "-f", "h264", "pipe:1"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    out.is_ok_and(|o| o.status.success() && whole(&o.stdout))
}

/// 60 frames at 15 a second, as `v4l2_works` asks for them.
pub(crate) fn whole(stream: &[u8]) -> bool {
    let (mut frames, mut keys, mut headed) = (0, 0, false);
    AuSplitter::default().push(stream, |au| {
        headed |= frames == 0 && has_nal(au, 7) && has_nal(au, 5);
        keys += u32::from(has_nal(au, 5));
        frames += 1;
    });
    // the splitter keeps the last one, which waits for a next
    headed && keys >= 2 && frames >= 59
}

/// The Intel GPU's encoder or the Raspberry Pi's where it works, else x264 (`ENCODER=software`: always).
pub(crate) fn encoder(ffmpeg: &str) -> Encoder {
    let s = |v: &[&str]| v.iter().map(ToString::to_string).collect::<Vec<_>>();
    let plain = |args: &[&str]| Encoder {
        hw: vec![],
        upload: "format=yuv420p",
        args: s(args),
    };
    let preset = encoder_preset();
    // zerolatency drops x264's multi-frame lookahead buffer (~80 MB RAM and ~650 ms live latency saved)
    let software = plain(&[
        "-c:v",
        "libx264",
        "-preset",
        &preset,
        "-tune",
        "zerolatency",
        "-sc_threshold",
        "0",
        "-threads",
        "2",
    ]);
    if software_only() {
        return software;
    }
    for e in std::fs::read_dir("/dev/dri").into_iter().flatten().flatten() {
        let node = e.file_name().to_string_lossy().into_owned();
        let intel =
            std::fs::read_to_string(format!("/sys/class/drm/{node}/device/vendor")).is_ok_and(|v| v.trim() == "0x8086");
        if !node.starts_with("renderD") || !intel {
            continue;
        }
        let hw = s(&[
            "-init_hw_device",
            &format!("vaapi=va:/dev/dri/{node}"),
            "-filter_hw_device",
            "va",
        ]);
        let ok = Command::new(ffmpeg)
            .args(["-hide_banner", "-loglevel", "error", "-nostdin"])
            .args(&hw)
            .args([
                "-f",
                "lavfi",
                "-i",
                "testsrc=size=320x240:rate=1",
                "-frames:v",
                "1",
                "-vf",
                "format=nv12,hwupload",
                "-c:v",
                "h264_vaapi",
                "-f",
                "null",
                "-",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if ok {
            return Encoder {
                hw,
                upload: "format=nv12,hwupload",
                args: s(&["-c:v", "h264_vaapi"]),
            };
        }
    }
    // the Pi's encoder is this device; its other video devices are its camera and its scaler
    if Path::new("/dev/video11").exists() && v4l2_works(ffmpeg) {
        return plain(&["-c:v", "h264_v4l2m2m"]);
    }
    software
}
