//! What the adapters say when the browser or the home computer fails them. They know no language: the
//! app hands them the words as it starts.

use std::sync::OnceLock;

/// The sentences, in the language of the page.
#[derive(Clone, Copy)]
pub(crate) struct Texts {
    /// the browser gave something else than was asked, and what
    pub(crate) unexpected_value: fn(&str) -> String,
    /// a status that isn't a success, without words
    pub(crate) http: fn(u16) -> String,
    pub(crate) cannot_share: fn() -> &'static str,
    pub(crate) connection_refused: fn() -> &'static str,
    pub(crate) no_answer: fn() -> &'static str,
    pub(crate) refused: fn() -> &'static str,
    pub(crate) no_key_database: fn() -> &'static str,
    pub(crate) key_database_failed: fn() -> &'static str,
}

static TEXTS: OnceLock<Texts> = OnceLock::new();

/// Once, as the app starts.
pub(crate) fn set_texts(texts: Texts) {
    let _ = TEXTS.set(texts);
}

pub(crate) fn texts() -> &'static Texts {
    TEXTS.get().expect("the texts are set as the app starts")
}
