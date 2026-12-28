//! Which of our languages suits what someone chose, or what their browser asks for.

use crate::locales::lang::Lang;

pub(crate) fn match_tag(tag: &str) -> Option<Lang> {
    let primary = tag.trim().split(['-', '_']).next()?;
    if primary.is_empty() {
        return None;
    }
    Lang::ALL
        .into_iter()
        .find(|lang| lang.android_code().eq_ignore_ascii_case(primary))
}

pub(crate) fn preferred_language(saved: Option<&str>, browser: impl IntoIterator<Item = impl AsRef<str>>) -> Lang {
    saved_language(saved)
        .or_else(|| browser.into_iter().find_map(|tag| match_tag(tag.as_ref())))
        .unwrap_or(Lang::En)
}

pub(crate) fn saved_language(saved: Option<&str>) -> Option<Lang> {
    saved?.split(',').find_map(match_tag)
}
