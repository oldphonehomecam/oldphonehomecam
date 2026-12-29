//! The Intel GPU's H.264 encoder (VA-API), where this computer has one that works.

use std::process::{Command, Stdio};

use crate::adapters::ffmpeg::encoder::Encoder;

/// The encoder on the first Intel GPU that encodes a test picture.
pub(crate) fn intel_gpu(ffmpeg: &str) -> Option<Encoder> {
    let s = |v: &[&str]| v.iter().map(ToString::to_string).collect::<Vec<_>>();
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
            return Some(Encoder {
                hw,
                upload: "format=nv12,hwupload",
                args: s(&["-c:v", "h264_vaapi"]),
            });
        }
    }
    None
}
