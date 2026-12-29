//! All words in Portuguese.

use super::words::Words;
use super::{
    account, auth, billing, camera_health, camera_page, camera_settings, camera_trouble, computers, dates, day, errors,
    health, link, login, page, pair, place, playback, reasons, recap, retention, saved, settings, settings_page, setup,
    shared, start, talk, tiles, video_file, view, watch, wifi,
};

pub const WORDS: Words = Words {
    page: page::pt::WORDS,
    start: start::pt::WORDS,
    setup: setup::pt::WORDS,
    watch: watch::pt::WORDS,
    tiles: tiles::pt::WORDS,
    view: view::pt::WORDS,
    video_file: video_file::pt::WORDS,
    playback: playback::pt::WORDS,
    day: day::pt::WORDS,
    recap: recap::pt::WORDS,
    saved: saved::pt::WORDS,
    health: health::pt::WORDS,
    camera_health: camera_health::pt::WORDS,
    settings_page: settings_page::pt::WORDS,
    camera_settings: camera_settings::pt::WORDS,
    retention: retention::pt::WORDS,
    settings: settings::pt::WORDS,
    account: account::pt::WORDS,
    billing: billing::pt::WORDS,
    computers: computers::pt::WORDS,
    pair: pair::pt::WORDS,
    wifi: wifi::pt::WORDS,
    place: place::pt::WORDS,
    camera_trouble: camera_trouble::pt::WORDS,
    camera_page: camera_page::pt::WORDS,
    talk: talk::pt::WORDS,
    link: link::pt::WORDS,
    login: login::pt::WORDS,
    auth: auth::pt::WORDS,
    dates: dates::pt::WORDS,
    errors: errors::pt::WORDS,
    reasons: reasons::pt::WORDS,
    shared: shared::pt::WORDS,
};
