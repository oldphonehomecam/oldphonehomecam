//! The day's film as a file.

use crate::actions::state::ctx::Ctx;
use crate::actions::wording::days::day_label;
use crate::actions::wording::lengths::recap_file;
use crate::adapters::clock;
use crate::adapters::object_url::revoke;
use crate::adapters::share_sheet::File;
use crate::locales::{fill, w};
use domain::DayRecap;
use leptos::prelude::*;

/// What to do once the film is here.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FilmStep {
    Play,
    Share,
    Save,
}

/// The day's film as a file: fetched once, then played, shared or saved.
#[derive(Clone, Copy)]
pub(crate) struct FilmFile {
    pub(crate) ctx: Ctx,
    pub(crate) url: RwSignal<Option<String>>,
    pub(crate) file: StoredValue<Option<File>, LocalStorage>,
    pub(crate) playing: RwSignal<bool>,
    pub(crate) busy: RwSignal<bool>,
    /// (what it says, it's a problem)
    pub(crate) line: RwSignal<Option<(String, bool)>>,
    /// the file is here: Share opens the share sheet at once (browsers allow it only right after a tap)
    pub(crate) ready: RwSignal<bool>,
    pub(crate) gone: StoredValue<bool>,
    pub(crate) title: StoredValue<String>,
    pub(crate) name: StoredValue<String>,
    pub(crate) hash: StoredValue<String>,
    /// the day, the home's name and its time zone
    pub(crate) about: StoredValue<(DayRecap, String, String)>,
}

impl FilmFile {
    pub(crate) fn new(hash: String, home: String, r: DayRecap, tz: String) -> Self {
        let url = RwSignal::new(None::<String>);
        let gone = StoredValue::new(false);
        on_cleanup(move || {
            gone.set_value(true);
            if let Some(u) = url.get_untracked() {
                revoke(&u);
            }
        });
        let label = day_label(r.start, &tz, clock::now_ms(), true);
        Self {
            ctx: expect_context::<Ctx>(),
            url,
            file: StoredValue::new_local(None::<File>),
            playing: RwSignal::new(false),
            busy: RwSignal::new(false),
            line: RwSignal::new(None::<(String, bool)>),
            ready: RwSignal::new(false),
            gone,
            title: StoredValue::new(fill(w().recap.share_title, &[("home", &home), ("label", &label)])),
            name: StoredValue::new(recap_file(&home, r.start, &tz, "mp4")),
            hash: StoredValue::new(hash),
            about: StoredValue::new((r, home, tz)),
        }
    }
}
