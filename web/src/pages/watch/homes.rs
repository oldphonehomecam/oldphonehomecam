//! The first page once the homes are known: its header, its notices, and each home.

use crate::adapters::page;
use crate::components::checks::sentence::Sentence;
use crate::components::header::Header;
use crate::components::home_control::HomeControl;
use crate::components::notice::notice;
use crate::locales::w;
use crate::pages::watch::home::Home;
use crate::pages::watch::nothing_yet::NoHome;
use crate::pages::watch::page_state::FirstPage;
use leptos::prelude::*;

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
