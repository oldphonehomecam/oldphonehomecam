//! With several homes, each one's sentence at the top of the page: a home puts its own in, and takes it
//! out when it goes.

use crate::actions::checks::open_checks::Checks;
use leptos::prelude::*;

/// With several homes: each one's sentence, at the top of the page.
#[derive(Clone, Copy)]
pub(crate) struct Lines(pub(crate) RwSignal<Vec<(String, Checks)>>);

impl Lines {
    /// The page's lines, for its homes to fill: (each home's id, its checks).
    pub(crate) fn provide() -> RwSignal<Vec<(String, Checks)>> {
        let lines = RwSignal::new(Vec::<(String, Checks)>::new());
        provide_context(Self(lines));
        lines
    }

    /// This home's line, while it shows.
    pub(crate) fn keep(id: String, checks: Checks) {
        let lines = expect_context::<Self>().0;
        lines.update(|l| l.push((id.clone(), checks)));
        on_cleanup(move || {
            lines.try_update(|l| l.retain(|x| x.0 != id));
        });
    }
}
