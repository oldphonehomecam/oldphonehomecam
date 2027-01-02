//! Decisions and arithmetic, without the browser.

pub(crate) mod account_answers;
#[cfg(test)]
mod account_answers_tests;
pub(crate) mod alerts_form;
pub(crate) mod alerts_payload;
pub(crate) mod alerts_presets;
#[cfg(test)]
mod alerts_presets_tests;
pub(crate) mod base64url;
#[cfg(test)]
mod base64url_tests;
pub(crate) mod code_format;
#[cfg(test)]
mod code_format_tests;
pub(crate) mod crop;
#[cfg(test)]
mod crop_tests;
pub(crate) mod day_groups;
#[cfg(test)]
mod day_groups_tests;
pub(crate) mod day_words;
pub(crate) mod file_name;
pub(crate) mod login_refusals;
#[cfg(test)]
mod login_refusals_tests;
pub(crate) mod one_download;
#[cfg(test)]
mod one_download_tests;
pub(crate) mod parts;
pub(crate) mod play_time;
pub(crate) mod qr_path;
pub(crate) mod retention;
pub(crate) mod voice_samples;
