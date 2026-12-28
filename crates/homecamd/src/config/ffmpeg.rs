//! Which ffmpeg: `FFMPEG`, else the one on the path.

pub(crate) fn ffmpeg() -> String {
    std::env::var("FFMPEG").unwrap_or_else(|_| "ffmpeg".into())
}
