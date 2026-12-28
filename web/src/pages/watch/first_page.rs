//! The first page: how each home is, its cameras and today's videos.

use crate::actions::checks::open_checks::Checks;
use crate::actions::connection::watching::Watching;
use crate::actions::filming::left_camera::left_camera;
use crate::actions::frame::Frame;
use crate::actions::recap::recaps::Recaps;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::page;
use crate::adapters::page::focus_soon;
use crate::components::login::owner_panel::OwnerPanel;
use crate::components::login::whole_page::LoginPage;
use crate::locales::w;
use crate::models::want::Want;
use crate::pages::camera_view::layout::CameraView;
use crate::pages::recap::day_page::DayPage;
use crate::pages::watch::adding::Adding;
use crate::pages::watch::greet::{greet_after_login, greet_owner, owner_control};
use crate::pages::watch::home::Lines;
use crate::pages::watch::homes::{FirstPage, homes};
use crate::pages::watch::listening::{Listening, after_a_while, scroll_to_home};
use crate::pages::watch::nothing_yet::{NoCloud, Skeleton};
use crate::pages::watch::screen::Screen;
use crate::pages::watch::titles::{back_label, home_title};
use leptos::prelude::*;

/// The first page: how each home is, its cameras and today's videos; over it, a camera's view or a
/// day's page.
#[component]
pub fn Watch() -> impl IntoView {
    let frame = expect_context::<Frame>();
    let watching = expect_context::<Watching>();
    let Watching { ctx, conn, .. } = watching;
    let (need_login, free_gate) = (conn.need_login, conn.free_gate);
    provide_context(ctx);
    let recaps = Recaps::new();
    provide_context(recaps);
    // the day page shown, by home: a new day keeps the page, another home makes a new one
    let recap_home = Memo::new(move |_| {
        recaps
            .open
            .with(|o| o.as_ref().map(|o| o.0.info.with(|s| s.id.clone())))
    });
    let slow = RwSignal::new(false);
    let adding = Adding::new();

    watching.enter();
    after_a_while(slow);
    let listening = Listening::start(ctx, recaps);
    let several = Memo::new(move |_| ctx.homes.with(|v| v.len() > 1));
    scroll_to_home(ctx, several);

    let panel = owner_control(ctx, &conn);
    let screen = Screen::new(ctx, need_login);
    on_cleanup(move || {
        listening.stop();
        conn.open_panel.set_value(None);
        watching.leave();
        if let Some(d) = page::window().document() {
            d.set_title("Old Phone Home Cam");
        }
    });

    home_title(ctx, screen.open, recaps, need_login, free_gate);
    let open = Callback::new(move |(home, w): (HomeCtx, Want)| screen.open(home, w));
    recaps.opens.set_value(Some(open));
    let show = Callback::new(move |(home, w): (HomeCtx, Want)| screen.show(home, w));
    let nav = screen.nav(back_label(ctx, recaps));

    let logged_in = greet_owner(ctx, panel, screen);
    let in_from_outside = greet_after_login(ctx, &conn);
    let close_panel = Callback::new(move |()| panel.close());
    adding.focus_after();
    adding.open_from_address(ctx);
    // came here from this device's running camera page, which stopped it: say so (DESIGN §7)
    let left_camera = RwSignal::new(left_camera());
    // with several homes, a sentence for each at the top of the page: (its id, its checks)
    let lines = RwSignal::new(Vec::<(String, Checks)>::new());
    provide_context(Lines(lines));
    let gate = move || need_login.get() || free_gate.get();
    let title = Signal::derive(move || {
        ctx.homes.with(|v| {
            if let [one] = v.as_slice() {
                one.name.clone()
            } else {
                w().shared.your_cameras.into()
            }
        })
    });
    let close_notice = Callback::new(move |()| {
        screen.notice.set(None);
        focus_soon("#page-title");
    });
    let add = Callback::new(move |to| adding.open(to));
    let page = FirstPage {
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
        home_made: adding.to_new_home(ctx),
    };

    view! {
        // the owner's log-in panel, above whichever screen shows
        <Show when=move || panel.is_open() && !ctx.owner.get()>
            <OwnerPanel on_done=logged_in on_cancel=close_panel />
        </Show>
        <div class="overview" style:display=move || if (screen.open.with(Option::is_some) || recap_home.with(Option::is_some)) && !gate() { "none" } else { "" }>
            <Show when=move || need_login.get()>
                <LoginPage why=conn.why.into() on_done=in_from_outside />
            </Show>
            <Show when=move || free_gate.get()>
                <NoCloud />
            </Show>
            <Show when=move || !gate() && !ctx.loaded.get()>
                <Skeleton connecting=Signal::derive(move || slow.get() && frame.banner.with(Option::is_none)) />
            </Show>
            <Show when=move || !gate() && ctx.loaded.get()>{homes(page)}</Show>
        </div>
        {move || screen.open.get().map(|(home, want)| view! { <CameraView home=home want=want nav=nav /> })}
        <div style:display=move || if screen.open.with(Option::is_some) { "none" } else { "" }>
            {move || recap_home.get().and_then(|_| recaps.open.get_untracked()).map(|(home, _)| view! { <DayPage home=home /> })}
        </div>
        {adding.page()}
    }
}
