//! Settings (`/settings`; `/account`, which the Android app's tab opens, is the same page): one list with
//! lines, in the order of how often each thing is wanted (docs/design/09-settings.md). On the home computer's
//! own page there is no account: only the cameras, their videos, the home computers.

use crate::actions::connection::read_account::read_account;
use crate::actions::connection::watching::Watching;
use crate::adapters::page::focus_soon;
use crate::components::header::Header;
use crate::components::login::owner_panel::OwnerPanel;
use crate::components::login::whole_page::LoginPage;
use crate::components::notice::notice;
use crate::locales::w;
use crate::pages::settings::camera_screen::CameraScreen;
use crate::pages::settings::follow::{News, follow_login_state, follow_wanted_camera};
use crate::pages::settings::home_part::HomePart;
use crate::pages::settings::lists::SettingsLists;
use crate::pages::watch::greet::greet_after_login;
use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::use_navigate;

#[component]
pub fn SettingsPage() -> impl IntoView {
    let watching = expect_context::<Watching>();
    let Watching { ctx, conn, .. } = watching;
    let frame = ctx.frame;
    provide_context(ctx);
    watching.enter();
    let screen = CameraScreen::new();
    on_cleanup(move || watching.leave());

    let homes = Memo::new(move |_| ctx.homes.with(|v| v.iter().map(|s| s.id.clone()).collect::<Vec<_>>()));
    let news: News = RwSignal::new(None);
    let deleted = RwSignal::new(Option::<String>::None);
    follow_wanted_camera(ctx, screen, news);
    read_account(conn);
    follow_login_state(conn, screen);

    let logged_in = greet_after_login(ctx, &conn);
    let ready = Memo::new(move |_| ctx.loaded.get() || conn.free_gate.get());
    // on the home Wi-Fi, whether this is the owner is known once connected
    let locked = Memo::new(move |_| ctx.lan.get() && !ctx.owner.get());
    let main = Memo::new(move |_| !conn.need_login.get() && ready.get() && !locked.get());
    let lists = SettingsLists::new(conn, homes, deleted);
    let list = move || if screen.open.with(Option::is_some) { "none" } else { "" };

    let navigate = StoredValue::new(use_navigate());
    let to_cameras = move || navigate.with_value(|n| n("/watch", NavigateOptions::default()));
    // the app has its own tab for the cameras, but not on the home Wi-Fi
    let back = (!frame.embedded || ctx.lan.get_untracked()).then(|| {
        (
            Signal::stored(w().shared.your_cameras.to_string()),
            Callback::new(move |()| frame.guard(to_cameras)),
        )
    });
    let owner_gate = Memo::new(move |_| !conn.need_login.get() && locked.get() && ctx.connected.get());
    view! {
        {move || deleted.get().map(|t| notice("ok", w().settings_page.your_account_was_deleted.into(), t, None))}
        <Show when=move || conn.need_login.get()>
            <LoginPage why=conn.why.into() on_done=logged_in />
        </Show>
        <Show when=move || owner_gate.get()>
            <OwnerPanel page=true on_done=Callback::new(move |()| { ctx.owner.set(true); frame.say(w().settings_page.logged_in_as_the_owner, false); focus_soon("#page-title"); }) on_cancel=Callback::new(move |()| to_cameras()) />
        </Show>
        <div class="set-page" style:display=move || if conn.need_login.get() || owner_gate.get() { "none" } else { "" }>
            <div style:display=list>
                {match back {
                    Some(b) => view! { <Header back=b title=w().settings.title id="page-title" /> }.into_any(),
                    None => view! { <Header title=w().settings.title id="page-title" /> }.into_any(),
                }}
                {move || news.get().map(|(tone, l1, l2)| notice(tone, l1, l2, Some((w().shared.ok, Callback::new(move |()| news.set(None))))))}
                <Show when=move || !conn.need_login.get() && (!ready.get() || locked.get() && !ctx.connected.get())>
                    <div class="acc-wait" role="status" aria-label=w().settings_page.loading_settings><div class="sk"></div><div class="sk"></div></div>
                </Show>
            </div>
            <Show when=move || main.get()>
                <For each=move || homes.get() key=Clone::clone let:id>
                    <HomePart id=id screen=screen news=news />
                </For>
                <div style:display=list>{lists.view()}</div>
            </Show>
        </div>
    }
}
