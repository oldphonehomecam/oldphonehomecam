//! Changes the account's password, or adds one.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::adapters::page::focus_soon;
use leptos::prelude::*;

/// The account's password, being changed (or added).
#[derive(Clone, Copy)]
pub(crate) struct PasswordChange {
    pub(crate) ctx: Ctx,
    pub(crate) now: RwSignal<String>,
    pub(crate) new: RwSignal<String>,
    pub(crate) shown: RwSignal<bool>,
    pub(crate) open: RwSignal<bool>,
    /// what was done, in the row
    pub(crate) done: RwSignal<String>,
    /// which field is wrong, and why
    pub(crate) bad: RwSignal<Option<(&'static str, String)>>,
    pub(crate) busy: RwSignal<bool>,
}

impl PasswordChange {
    pub(crate) fn new(ctx: Ctx) -> Self {
        let (now, new, shown) = (
            RwSignal::new(String::new()),
            RwSignal::new(String::new()),
            RwSignal::new(false),
        );
        let (open, done) = (RwSignal::new(false), RwSignal::new(String::new()));
        Self {
            ctx,
            now,
            new,
            shown,
            open,
            done,
            bad: RwSignal::new(None),
            busy: RwSignal::new(false),
        }
    }

    pub(crate) fn fail(self, field: &'static str, why: String) {
        self.bad.set(Some((field, why)));
        focus_soon(format!("#{field}"));
    }
}
