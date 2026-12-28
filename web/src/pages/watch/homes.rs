//! The first page once the homes are known: its header, its notices, and each home.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::checks::open_checks::Checks;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::adapters::page;
use crate::components::checks::sentence::Sentence;
use crate::components::header::Header;
use crate::components::home_control::HomeControl;
use crate::components::notice::notice;
use crate::locales::w;
use crate::models::want::Want;
use crate::pages::watch::home::Home;
use crate::pages::watch::nothing_yet::NoHome;
use crate::pages::watch::screen::Screen;
use leptos::prelude::*;

/// The first page's own state, for its parts.
#[derive(Clone, Copy)]
pub(crate) struct FirstPage {
    pub(crate) ctx: Ctx,
    pub(crate) screen: Screen,
    pub(crate) several: Memo<bool>,
    /// the camera page this device was on, which it left
    pub(crate) left_camera: RwSignal<Option<String>>,
    pub(crate) lines: RwSignal<Vec<(String, Checks)>>,
    pub(crate) title: Signal<String>,
    pub(crate) open: Callback<(HomeCtx, Want)>,
    pub(crate) show: Callback<(HomeCtx, Want)>,
    pub(crate) close_notice: Callback<()>,
    /// "+ Add a camera": to (`home_id`, `home_name`), from what
    pub(crate) add: Callback<(String, String, String)>,
    pub(crate) home_made: Callback<(String, String)>,
}

/// The page once the homes are known: its header, its notices, and each home.
pub(crate) fn homes(p: FirstPage) -> impl IntoView {
    let FirstPage {
        ctx,
        screen,
        several,
        left_camera,
        lines,
        title,
        open,
        show,
        close_notice,
        add,
        home_made,
    } = p;
    view! {
        <Header title=title id="page-title"><HomeControl /></Header>
        {move || screen.notice.get().map(|(tone, l1, l2)| notice(tone, l1, l2, Some((w().shared.ok, close_notice))))}
        {move || left_camera.get().map(|url| {
            let again = Callback::new(move |()| {
                let _ = page::window().location().assign(&url);
            });
            notice("info", w().watch.the_camera_on_this_device.into(), w().watch.you_left_its_page, Some((w().watch.start_it_again, again)))
        })}
        <Show when=move || several.get()>
            <div class="lines">
                <For each=move || lines.get() key=|l| l.0.clone() let((_, n))>
                    <Sentence n=n named=Signal::stored(true) />
                </For>
            </div>
        </Show>
        <Show when=move || ctx.homes.with(Vec::is_empty)>
            <NoHome on_made=home_made />
        </Show>
        <For each=move || ctx.homes.get() key=|s| s.id.clone() let:info>
            <Home info=info several=several open=open wanted=screen.wanted show=show on_add_camera=add />
        </For>
    }
}
