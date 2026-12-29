//! Talking through a camera.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Talk {
    pub canceled: &'static str,
    pub hold_to_talk: &'static str,
    pub is_playing_it: &'static str,
    pub it_wasnt_played: &'static str,
    pub let_go_to_send: &'static str,
    pub loud: &'static str,
    pub mic_error: &'static str,
    pub microphone_blocked: &'static str,
    pub microphone_failed: &'static str,
    pub microphone_insecure: &'static str,
    pub normal: &'static str,
    pub not_connected: &'static str,
    pub opening_the_microphone: &'static str,
    pub play_a_test_sound: &'static str,
    pub played_on: &'static str,
    pub playing: &'static str,
    pub plays_it_on_its_speaker: &'static str,
    pub quiet: &'static str,
    pub record_failed: &'static str,
    pub sending: &'static str,
    pub speak_now: &'static str,
    pub speaking_time: &'static str,
    pub tap_to_send: &'static str,
    pub test_played: &'static str,
    pub this_device_has_no_microphone: &'static str,
    pub too_short: &'static str,
    pub voice_hint: &'static str,
    pub volume: &'static str,
    pub volume_hint: &'static str,
    pub volume_percent: &'static str,
    pub your_voice: &'static str,
}
