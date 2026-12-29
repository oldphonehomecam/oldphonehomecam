//! All words in Spanish.

use super::words::Words;
use super::{
    account, auth, billing, camera_health, camera_page, camera_settings, camera_trouble, computers, dates, day, errors,
    health, link, login, page, pair, place, playback, reasons, recap, retention, saved, settings, settings_page, setup,
    shared, start, talk, tiles, video_file, view, watch, wifi,
};

pub const WORDS: Words = Words {
    page: page::es::WORDS,
    start: start::es::WORDS,
    setup: setup::es::WORDS,
    watch: watch::es::WORDS,
    tiles: tiles::es::WORDS,
    view: view::es::WORDS,
    video_file: video_file::es::WORDS,
    playback: playback::es::WORDS,
    day: day::es::WORDS,
    recap: recap::es::WORDS,
    saved: saved::es::WORDS,
    health: health::es::WORDS,
    camera_health: camera_health::es::WORDS,
    settings_page: settings_page::es::WORDS,
    camera_settings: camera_settings::es::WORDS,
    retention: retention::es::WORDS,
    settings: settings::es::WORDS,
    account: account::es::WORDS,
    billing: billing::es::WORDS,
    computers: computers::es::WORDS,
    pair: pair::es::WORDS,
    wifi: wifi::es::WORDS,
    place: place::es::WORDS,
    camera_trouble: camera_trouble::es::WORDS,
    camera_page: camera_page::es::WORDS,
    talk: talk::es::WORDS,
    link: link::es::WORDS,
    login: login::es::WORDS,
    auth: auth::es::WORDS,
    dates: dates::es::WORDS,
    errors: errors::es::WORDS,
    reasons: reasons::es::WORDS,
    shared: shared::es::WORDS,
};
