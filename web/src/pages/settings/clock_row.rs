//! The clock times are written on.

use crate::actions::homes::ctx::Ctx;
use crate::actions::settings::op::Op;
use crate::actions::wording::times::use_clock;
use crate::adapters::http;
use crate::components::switch::Switch;
use crate::locales::w;
use leptos::prelude::*;
use protocol::answers::Clock;

/// How times are written, everywhere: here, on the home's own page, in the recap and its email.
#[component]
pub(crate) fn ClockRow() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let op = Op::new();
    let on = Memo::new(move |_| ctx.account.with(|a| a.hour12));
    let set = Callback::new(move |want: bool| {
        let body = serde_json::json!({ "hour12": want });
        op.run(
            w().settings.change_failed,
            async move { http::read::<Clock>("PUT", "/api/me/clock", Some(body)).await },
            move |_| {
                ctx.account.update(|a| a.hour12 = Some(want));
                use_clock(want);
                ctx.frame.say(
                    if want {
                        w().account.account_12_hour_clock_on
                    } else {
                        w().account.account_12_hour_clock_off
                    },
                    false,
                );
                // what is kept for the next visit says so too
                ctx.refresh();
            },
        );
    });
    let line = Signal::derive(move || {
        if on.get() == Some(true) {
            w().account.times_show_as_2_05.to_string()
        } else {
            w().account.times_show_as_14_05.to_string()
        }
    });
    view! {
        <Show when=move || on.with(Option::is_some)>
            <li>
                <Switch id="clock12" title=Signal::stored(w().account.account_12_hour_clock.to_string()) line=line on=Signal::derive(move || on.get() == Some(true)) off=op.busy set=set />
                {op.error()}
            </li>
        </Show>
    }
}
