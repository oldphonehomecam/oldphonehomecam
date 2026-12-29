//! How much of the account's limits is used.

use crate::actions::state::ctx::Ctx;
use crate::actions::wording::lengths::gb;
use crate::locales::{fill, w};
use leptos::prelude::*;

/// How much of a limit is used: words, and a bar.
pub(crate) fn meter(label: &'static str, used: u64, limit: u64) -> impl IntoView {
    let p = if limit == 0 {
        0.0
    } else {
        (used as f64 / limit as f64 * 100.0).clamp(0.0, 100.0)
    };
    let words = if limit == 0 {
        fill(w().account.used, &[("size", &gb(used))])
    } else {
        fill(w().account.used_of_limit, &[("size", &gb(used)), ("size2", &gb(limit))])
    };
    let full = p >= 90.0;
    view! {
        <li>
            <div class="srow meter-row">
                <span class="text"><span class="title">{label}</span><span class="sub">{words}</span></span>
                <div class="meter" role="progressbar" aria-label=label aria-valuenow=format!("{p:.0}") aria-valuemin="0" aria-valuemax="100">
                    <div class="meter-fill" class:bad=full style=format!("width: {p:.1}%")></div>
                </div>
            </div>
        </li>
    }
}

/// The cloud's space, and what was watched from outside this month.
#[component]
pub(crate) fn SpaceRows() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    move || {
        let a = ctx.account.get();
        view! {
            {(a.limits.storage_bytes > 0 || a.storage_used > 0).then(|| meter(w().account.space, a.storage_used, a.limits.storage_bytes))}
            {(a.limits.egress_bytes > 0 || a.egress_used > 0).then(|| meter(w().account.watched_from_outside_this_month, a.egress_used, a.limits.egress_bytes))}
        }
    }
}
