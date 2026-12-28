//! The languages we speak.

use crate::locales::words::Words;
use crate::locales::{de, en, es, fr, pt};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
    Pt,
    De,
    Fr,
}

impl Lang {
    pub const ALL: [Self; 5] = [Self::En, Self::Es, Self::Pt, Self::De, Self::Fr];

    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
            Self::Pt => "pt-BR",
            Self::De => "de",
            Self::Fr => "fr",
        }
    }

    pub const fn android_code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
            Self::Pt => "pt",
            Self::De => "de",
            Self::Fr => "fr",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Es => "Español",
            Self::Pt => "Português",
            Self::De => "Deutsch",
            Self::Fr => "Français",
        }
    }

    pub const fn one(self, n: i64) -> bool {
        n == 1 || matches!(self, Self::Fr) && n == 0
    }

    pub(crate) const fn words(self) -> &'static Words {
        match self {
            Self::En => &en::WORDS,
            Self::Es => &es::WORDS,
            Self::Pt => &pt::WORDS,
            Self::De => &de::WORDS,
            Self::Fr => &fr::WORDS,
        }
    }
}
