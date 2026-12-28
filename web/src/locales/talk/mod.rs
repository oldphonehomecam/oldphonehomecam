//! Talking through a camera.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Talk {
    pub sound_its_browser_couldnt_play_it: &'static str,
    pub sound_its_page_needs_a_tap: &'static str,
    pub talk_0: &'static str,
    pub already_playing: &'static str,
    pub browsers_allow_the_microphone_only: &'static str,
    pub canceled: &'static str,
    pub couldnt_record_it_try_again: &'static str,
    pub hold_to_talk: &'static str,
    pub is_playing_it: &'static str,
    pub it_wasnt_played: &'static str,
    pub let_go_to_send: &'static str,
    pub loud: &'static str,
    pub mic_error: &'static str,
    pub no_answer_came: &'static str,
    pub normal: &'static str,
    pub not_connected_try_again_when: &'static str,
    pub opening_the_microphone: &'static str,
    pub play_a_test_sound: &'static str,
    pub played_did_you_hear_three: &'static str,
    pub played_on: &'static str,
    pub playing: &'static str,
    pub plays_it_on_its_speaker: &'static str,
    pub quiet: &'static str,
    pub sending: &'static str,
    pub speak_now: &'static str,
    pub tap_to_send: &'static str,
    pub that_was_too_short_hold: &'static str,
    pub the_android_app_sets_the: &'static str,
    pub the_microphone_didnt_start_try: &'static str,
    pub this_device_has_no_microphone: &'static str,
    pub volume: &'static str,
    pub volume_percent: &'static str,
    pub while_you_watch_live_hold: &'static str,
    pub your_browser_blocks_the_microphone: &'static str,
    pub your_voice: &'static str,
}
