//! All words in French.

use super::words::Words;
use super::{
    account, auth, billing, camera_health, camera_page, camera_settings, camera_trouble, computers, dates, day, errors,
    health, link, login, page, pair, place, playback, reasons, recap, retention, saved, settings, settings_page, setup,
    shared, start, talk, tiles, video_file, view, watch, wifi,
};

pub const WORDS: Words = Words {
    page: page::fr::WORDS,
    start: start::fr::WORDS,
    setup: setup::fr::WORDS,
    watch: watch::fr::WORDS,
    tiles: tiles::fr::WORDS,
    view: view::fr::WORDS,
    video_file: video_file::fr::WORDS,
    playback: playback::fr::WORDS,
    day: day::fr::WORDS,
    recap: recap::fr::WORDS,
    saved: saved::fr::WORDS,
    health: health::fr::WORDS,
    camera_health: camera_health::fr::WORDS,
    settings_page: settings_page::fr::WORDS,
    camera_settings: camera_settings::fr::WORDS,
    retention: retention::fr::WORDS,
    settings: settings::fr::WORDS,
    account: account::fr::WORDS,
    billing: billing::fr::WORDS,
    computers: computers::fr::WORDS,
    pair: pair::fr::WORDS,
    wifi: wifi::fr::WORDS,
    place: place::fr::WORDS,
    camera_trouble: camera_trouble::fr::WORDS,
    camera_page: camera_page::fr::WORDS,
    talk: talk::fr::WORDS,
    link: link::fr::WORDS,
    login: login::fr::WORDS,
    auth: auth::fr::WORDS,
    dates: dates::fr::WORDS,
    errors: errors::fr::WORDS,
    reasons: reasons::fr::WORDS,
    shared: shared::fr::WORDS,
};
