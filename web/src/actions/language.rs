//! The language of the app: the one chosen in it, else the phone's or browser's; and choosing another.

use crate::adapters::android::{android_app_language, android_set_language, android_system_language};
use crate::adapters::page::reload;
use crate::adapters::page_language::{browser_languages, set_page_language};
use crate::adapters::storage::{local_get, local_keep};
use crate::locales::lang::Lang;
use crate::locales::preference::{preferred_language, saved_language};
use crate::locales::{lang, set_language};

const LANG_KEY: &str = "homecam.lang";

/// Once, as the app starts: which language it speaks, also as the page's `lang`.
pub(crate) fn start_language() {
    let saved = match android_app_language() {
        Some(tags) => saved_language((!tags.trim().is_empty()).then_some(tags.as_str())),
        None => saved_language(local_get(LANG_KEY).as_deref()),
    };
    let current = saved.unwrap_or_else(|| {
        if let Some(tags) = android_system_language().filter(|t| !t.trim().is_empty()) {
            return preferred_language(None, tags.split(','));
        }
        preferred_language(None, browser_languages())
    });
    set_language(saved, current);
    set_page_language(lang().code());
}

/// Keep a choice (none: the phone's or browser's) and speak it: the Android app restarts the page itself.
pub(crate) fn choose(choice: Option<Lang>) -> bool {
    let stored = local_keep(LANG_KEY, choice.map(Lang::code));
    if android_set_language(choice.map(Lang::android_code)) {
        return true;
    }
    stored && reload()
}
