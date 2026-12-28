//! The daily recap by email.

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::settings::home_change::{home_row_title, home_url};
use crate::actions::settings::op::Op;
use crate::actions::wording::times::hour_label;
use crate::adapters::http;
use crate::components::switch::Switch;
use crate::locales::{fill, w};
use leptos::prelude::*;

/// The daily recap by email, where the server sends it.
#[component]
pub(crate) fn RecapRow(home: HomeCtx, several: bool) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let op = Op::new();
    let to = Memo::new(move |_| home.meta(ctx).and_then(|m| m.recap_email));
    let on = Memo::new(move |_| home.meta(ctx).is_some_and(|m| m.recap_email_on));
    let set = Callback::new(move |want: bool| {
        let url = home_url(home, "/recap-email");
        let body = serde_json::json!({ "on": want }).to_string();
        op.run(
            w().settings.change_failed,
            async move { http::fetch_method("PUT", &url, Some(&body)).await },
            move |_| {
                let id = home.info.with_untracked(|s| s.id.clone());
                ctx.home_meta.update(|m| {
                    if let Some(m) = m.get_mut(&id) {
                        m.recap_email_on = want;
                    }
                });
                ctx.frame.say(
                    if want {
                        w().settings_page.daily_recap_by_email_on
                    } else {
                        w().settings_page.daily_recap_by_email_off
                    },
                    false,
                );
            },
        );
    });
    let id = home.info.with_untracked(|s| format!("recap-{}", s.id));
    move || {
        to.get().map(|to| {
            let line = Signal::derive(
                move || if on.get() { fill(w().camera_settings.recap_on, &[("time", &hour_label(8)), ("to", &to)]) } else { fill(w().settings_page.off_it_would_go_to, &[("to", &to)]) },
            );
            view! {
                <li>
                    <Switch id=id.clone() title=Signal::stored(home_row_title(home, several, w().settings_page.recap_email, w().settings_page.recap_email_home)) line=line on=on off=op.busy set=set />
                    {op.error()}
                </li>
            }
        })
    }
}
