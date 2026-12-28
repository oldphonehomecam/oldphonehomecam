//! One thing asked of the server from a row.

use crate::actions::wording::reasons::reason;
use crate::locales::fill;
use crate::models::res::Res;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// One thing asked of the server from a row: busy meanwhile, and what went wrong.
#[derive(Clone, Copy)]
pub(crate) struct Op {
    pub busy: RwSignal<bool>,
    pub err: RwSignal<String>,
}

impl Op {
    pub(crate) fn new() -> Self {
        Self {
            busy: RwSignal::new(false),
            err: RwSignal::new(String::new()),
        }
    }

    /// Ask, then `ok` with the answer; else say "Couldn't <what>: <why>".
    pub(crate) fn run(
        self,
        failure: &'static str,
        ask: impl Future<Output = Res<String>> + 'static,
        ok: impl FnOnce(String) + 'static,
    ) {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.err.set(String::new());
        spawn_local(async move {
            let r = ask.await;
            // the row may have gone meanwhile
            if self.busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(body) => ok(body),
                Err(e) => self.err.set(fill(failure, &[("error", &reason(&e))])),
            }
        });
    }
}
