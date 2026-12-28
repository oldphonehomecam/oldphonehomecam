//! Which language the app speaks: the chosen one, else the phone's or browser's.

use crate::locales::lang::Lang;
use crate::locales::preference::{preferred_language, saved_language};
use crate::locales::words::Words;
use crate::util;

pub(crate) const LANG_KEY: &str = "homecam.lang";

thread_local! {
    static SAVED: Option<Lang> = if cfg!(target_arch = "wasm32") {
        match util::android_app_language() {
            Some(tags) => saved_language((!tags.trim().is_empty()).then_some(tags.as_str())),
            None => saved_language(util::local_get(LANG_KEY).as_deref()),
        }
    } else {
        None
    };
    static CURRENT: Lang = saved().unwrap_or_else(|| {
        if cfg!(target_arch = "wasm32") {
            if let Some(tags) = util::android_system_language().filter(|t| !t.trim().is_empty()) {
                return preferred_language(None, tags.split(','));
            }
            preferred_language(None, util::window().navigator().languages().iter().filter_map(|tag| tag.as_string()))
        } else {
            Lang::En
        }
    });
}

pub fn saved() -> Option<Lang> {
    SAVED.with(|saved| *saved)
}

pub fn lang() -> Lang {
    CURRENT.with(|lang| *lang)
}

pub fn w() -> &'static Words {
    lang().words()
}

pub fn init() {
    let lang = lang();
    if let Some(root) = util::window().document().and_then(|doc| doc.document_element()) {
        let _ = root.set_attribute("lang", lang.code());
    }
}

pub fn choose(choice: Option<Lang>) -> bool {
    let window = util::window();
    let stored = window.local_storage().ok().flatten().is_some_and(|storage| {
        match choice {
            Some(lang) => storage.set_item(LANG_KEY, lang.code()),
            None => storage.remove_item(LANG_KEY),
        }
        .is_ok()
    });
    if util::android_set_language(choice.map(Lang::android_code)) {
        return true;
    }
    stored && window.location().reload().is_ok()
}
