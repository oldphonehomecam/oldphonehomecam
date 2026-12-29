//! All words in English.

use super::words::Words;
use super::{
    account, auth, billing, camera_health, camera_page, camera_settings, camera_trouble, computers, dates, day, errors,
    health, link, login, page, pair, place, playback, reasons, recap, retention, saved, settings, settings_page, setup,
    shared, start, talk, tiles, video_file, view, watch, wifi,
};

pub const WORDS: Words = Words {
    page: page::en::WORDS,
    start: start::en::WORDS,
    setup: setup::en::WORDS,
    watch: watch::en::WORDS,
    tiles: tiles::en::WORDS,
    view: view::en::WORDS,
    video_file: video_file::en::WORDS,
    playback: playback::en::WORDS,
    day: day::en::WORDS,
    recap: recap::en::WORDS,
    saved: saved::en::WORDS,
    health: health::en::WORDS,
    camera_health: camera_health::en::WORDS,
    settings_page: settings_page::en::WORDS,
    camera_settings: camera_settings::en::WORDS,
    retention: retention::en::WORDS,
    settings: settings::en::WORDS,
    account: account::en::WORDS,
    billing: billing::en::WORDS,
    computers: computers::en::WORDS,
    pair: pair::en::WORDS,
    wifi: wifi::en::WORDS,
    place: place::en::WORDS,
    camera_trouble: camera_trouble::en::WORDS,
    camera_page: camera_page::en::WORDS,
    talk: talk::en::WORDS,
    link: link::en::WORDS,
    login: login::en::WORDS,
    auth: auth::en::WORDS,
    dates: dates::en::WORDS,
    errors: errors::en::WORDS,
    reasons: reasons::en::WORDS,
    shared: shared::en::WORDS,
};
