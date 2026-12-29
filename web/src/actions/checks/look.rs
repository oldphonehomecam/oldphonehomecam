//! A look over a home: what it knows while it lists the home's problems, and the list.

use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::models::problem::{Lead, Problem};
use domain::Health;

/// A look over a home, for its problems.
pub(crate) struct Look<'a> {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    pub(crate) h: &'a Health,
    pub(crate) tz: &'a str,
    /// the plan goes on and the home computer is there: cameras answer for themselves
    pub(crate) up: bool,
    pub(crate) v: Vec<Problem>,
}

impl Look<'_> {
    pub(crate) fn add(&mut self, broken: bool, headline: String, detail: String, todo: &str, lead: Lead) {
        self.v.push(Problem {
            broken,
            headline,
            short_headline: None,
            detail,
            todo: todo.into(),
            lead,
        });
    }
}
