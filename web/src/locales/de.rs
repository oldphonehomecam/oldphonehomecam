//! All words in German.

use super::words::Words;
use super::{
    account, auth, billing, camera_health, camera_page, camera_settings, camera_trouble, computers, dates, day, errors,
    health, link, login, page, pair, place, playback, reasons, recap, retention, saved, settings, settings_page, setup,
    shared, start, talk, tiles, video_file, view, watch, wifi,
};

pub const WORDS: Words = Words {
    page: page::de::WORDS,
    start: start::de::WORDS,
    setup: setup::de::WORDS,
    watch: watch::de::WORDS,
    tiles: tiles::de::WORDS,
    view: view::de::WORDS,
    video_file: video_file::de::WORDS,
    playback: playback::de::WORDS,
    day: day::de::WORDS,
    recap: recap::de::WORDS,
    saved: saved::de::WORDS,
    health: health::de::WORDS,
    camera_health: camera_health::de::WORDS,
    settings_page: settings_page::de::WORDS,
    camera_settings: camera_settings::de::WORDS,
    retention: retention::de::WORDS,
    settings: settings::de::WORDS,
    account: account::de::WORDS,
    billing: billing::de::WORDS,
    computers: computers::de::WORDS,
    pair: pair::de::WORDS,
    wifi: wifi::de::WORDS,
    place: place::de::WORDS,
    camera_trouble: camera_trouble::de::WORDS,
    camera_page: camera_page::de::WORDS,
    talk: talk::de::WORDS,
    link: link::de::WORDS,
    login: login::de::WORDS,
    auth: auth::de::WORDS,
    dates: dates::de::WORDS,
    errors: errors::de::WORDS,
    reasons: reasons::de::WORDS,
    shared: shared::de::WORDS,
};
