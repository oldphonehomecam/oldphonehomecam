//! The controls over a video.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Playback {
    pub playback_10_s: &'static str,
    pub playback_10_s_2: &'static str,
    pub back_10_seconds: &'static str,
    pub forward_10_seconds: &'static str,
    pub full_screen: &'static str,
    pub pause: &'static str,
    pub play: &'static str,
    pub position: &'static str,
    pub where_in_the_video: &'static str,
}
