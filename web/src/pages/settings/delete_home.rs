//! A home's end: deleting it, once asked again.

use crate::actions::settings::home_change::home_url;
use crate::actions::settings::op::Op;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::http;
use crate::adapters::page::focus_soon;
use crate::components::ask::Ask;
use crate::components::fold::Fold;
use crate::locales::{fill, w};
use leptos::prelude::*;

#[component]
pub(crate) fn DeleteRow(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let (open, op) = (RwSignal::new(false), Op::new());
    let erase = Callback::new(move |()| {
        let url = home_url(home, "");
        op.run(
            w().settings.delete_failed,
            async move { http::ask("DELETE", &url, None).await },
            move |_| {
                ctx.frame.say(w().settings_page.home_deleted, false);
                ctx.refresh();
                focus_soon("#page-title");
            },
        );
    });
    let name = move || home.info.with(|s| s.name.clone());
    view! {
        <li>
            <Fold title=Signal::derive(move || fill(w().settings_page.delete, &[("name", &name())])) line=Signal::stored(w().settings_page.delete_home_line.to_string()) open=open>
                <Ask question=fill(w().settings_page.delete_home_confirm, &[("name", &home.info.with_untracked(|s| s.name.clone()))]) keep=w().shared.keep_it act=w().shared.delete acting=w().settings_page.deleting
                    busy=op.busy.into() error=op.err on_keep=Callback::new(move |()| open.set(false)) on_act=erase />
            </Fold>
        </li>
    }
}
