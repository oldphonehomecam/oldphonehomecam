//! Which language the app speaks: worked out once as it starts (`actions::language`), English until then.

use crate::locales::lang::Lang;
use crate::locales::words::Words;
use std::cell::Cell;

thread_local! {
    /// the language chosen in the app, if any, and the one it speaks
    static LANGUAGE: Cell<(Option<Lang>, Lang)> = const { Cell::new((None, Lang::En)) };
}

/// Once, as the app starts.
pub fn set_language(saved: Option<Lang>, current: Lang) {
    LANGUAGE.with(|l| l.set((saved, current)));
}

pub fn saved() -> Option<Lang> {
    LANGUAGE.with(|l| l.get().0)
}

pub fn lang() -> Lang {
    LANGUAGE.with(|l| l.get().1)
}

pub fn w() -> &'static Words {
    lang().words()
}
