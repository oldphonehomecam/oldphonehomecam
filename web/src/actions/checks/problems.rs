//! What needs a look in a home, the worst first.

use crate::actions::checks::look::Look;
use crate::actions::homes::plan::plan_ended;
use crate::actions::state::computer_offline::computer_offline;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::models::problem::Problem;
use domain::Health;

/// What needs a look, the worst first; empty when nothing does. While the home computer is offline its
/// cameras being offline follows from it and isn't listed.
pub(crate) fn problems(ctx: Ctx, home: HomeCtx, h: &Health, tz: &str) -> Vec<Problem> {
    let cloud_only = home.cloud_only(ctx);
    let ended = plan_ended(ctx);
    let gone = computer_offline(ctx, home);
    let mut l = Look {
        ctx,
        home,
        h,
        tz,
        up: ended.is_none() && gone.is_none(),
        v: vec![],
    };
    if let Some(until) = &ended {
        l.plan(until);
    }
    if let Some((at, others)) = gone {
        l.computer_gone(at, others);
    }
    l.kept_nowhere();
    // cameras: offline ones, then those that send no picture, then those about to stop
    let up = l.up;
    let cameras: Vec<_> = h.cameras.iter().filter(|c| !c.pending && !c.retired).collect();
    for c in cameras.iter().filter(|c| up && !c.online) {
        l.offline(c);
    }
    for c in cameras.iter().filter(|c| c.online) {
        l.no_picture(c);
    }
    l.viewing_used_up();
    for c in cameras.iter().filter(|c| c.online) {
        l.power(c);
    }
    l.no_owner();
    // with several computers: one that is off, while the home goes on
    for c in h
        .computers
        .iter()
        .filter(|c| h.computer_online && c.code.is_none() && !c.online)
    {
        l.spare_gone(c);
    }
    if !cloud_only && gone.is_none() {
        l.space_and_link();
    }
    // broken before to do, each in the order above; an ended plan explains the rest
    l.v.sort_by_key(|p| (ended.is_none() && !p.broken, false));
    l.v
}
