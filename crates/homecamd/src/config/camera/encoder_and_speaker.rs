//! What a camera may use of this computer: its video encoder and its speaker.

/// x264's preset (`ENCODER_PRESET`), one that keeps up with a camera.
pub(crate) fn encoder_preset() -> String {
    std::env::var("ENCODER_PRESET")
        .ok()
        .filter(|p| matches!(p.as_str(), "ultrafast" | "superfast" | "veryfast" | "faster" | "fast"))
        .unwrap_or_else(|| "superfast".into())
}

/// `ENCODER=software`: x264, whatever this computer has.
pub(crate) fn software_only() -> bool {
    std::env::var("ENCODER").is_ok_and(|e| e == "software")
}

/// `SPEAKER=off` keeps it silent.
pub(crate) fn silent() -> bool {
    std::env::var("SPEAKER").is_ok_and(|v| v == "off")
}
