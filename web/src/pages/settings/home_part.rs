//! One home's cameras and videos in Settings.

use crate::actions::settings::gone::Gone;
use crate::actions::settings::why_fixed::home_off;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::camera_states::space;
use crate::adapters::page::set_title;
use crate::components::choices::off_line;
use crate::components::icon;
use crate::locales::{fill, w};
use crate::pages::camera_settings::layout::CameraSettingsPage;
use crate::pages::settings::camera_row::camera_row;
use crate::pages::settings::camera_screen::CameraScreen;
use crate::pages::settings::follow::News;
use crate::pages::settings::video_kept::VideoKept;
use domain::Camera;
use leptos::prelude::*;

/// One home's cameras and videos; or, when one is open, that camera's settings.
#[component]
pub(crate) fn HomePart(id: String, screen: CameraScreen, news: News) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let home = HomeCtx::follow(ctx, id);
    let info = home.info;
    // with one home, there is no other to tell it from
    let several = Memo::new(move |_| ctx.homes.with(|v| v.len() > 1));
    let cameras = Memo::new(move |_| {
        info.with(|s| {
            let mut v = s.cameras.clone();
            v.sort_by_key(|c| (!c.pending, c.settings.retired, c.name.to_lowercase()));
            v
        })
    });
    if ctx.lan.get_untracked() {
        home.load_health(ctx);
    }
    let gone = Callback::new(move |g: Gone| {
        ctx.frame.say(g.said(), false);
        news.set(Some(g.notice()));
        screen.back();
        ctx.refresh();
    });
    // one screen per camera; a new list keeps it
    let open = Memo::new(move |_| {
        screen
            .open
            .get()
            .filter(|id| cameras.with(|v| v.iter().any(|c| c.id == *id && !c.pending)))
    });
    let one = move |id: String| {
        let camera = Memo::new(move |was: Option<&Option<Camera>>| {
            cameras
                .with(|v| v.iter().find(|c| c.id == id).cloned())
                .or_else(|| was.cloned().flatten())
        });
        let name = Memo::new(move |_| camera.with(|c| c.as_ref().map_or_default(|c| c.name.clone())));
        Effect::new(move |_| set_title(&fill(w().page.title_camera_settings, &[("name", &name.get())])));
        view! { <CameraSettingsPage home=home camera=camera name=name back=Callback::new(move |()| screen.back()) back_to=w().settings.title gone=gone /> }
    };
    let why = Memo::new(move |_| home_off(ctx, home));
    let add_url = move || format!("/watch?home_id={}#add", info.with(|s| s.id.clone()));
    let disk = Memo::new(move |_| {
        home.health
            .with(|h| h.as_ref().map(|h| h.disk.clone()))
            .filter(|d| d.total > 0)
    });
    view! {
        <div style:display=move || if screen.open.with(Option::is_some) { "none" } else { "" }>
            <Show when=move || several.get()>
                <h2 class="set-home" translate="no">{move || info.with(|s| s.name.clone())}</h2>
            </Show>
            <section class="set-part">
                <h2>{w().shared.cameras}</h2>
                <ul class="set-list set-cameras">
                    {move || cameras.get().into_iter().map(|c| view! { <li>{camera_row(home, ctx, &c, screen)}</li> }).collect_view()}
                    <li><a class="srow add" href=add_url>{icon::plus()}<span class="text"><span class="title">{w().shared.add_camera}</span></span></a></li>
                </ul>
            </section>
            <section class="set-part">
                <h2>{w().settings_page.videos}</h2>
                {off_line(why.into())}
                <ul class="set-list">
                    <li class:srow-off=move || why.with(Option::is_some)><VideoKept home=home /></li>
                    {move || disk.get().map(|d| {
                        let (free, more) = space(&d, &home.tz());
                        view! { <li><div class="srow"><span class="text"><span class="title">{w().settings_page.home_computer_storage}</span><span class="sub">{format!("{free} · {more}")}</span></span></div></li> }
                    })}
                    <Show when=move || ctx.lan.get()>
                        <li><a class="srow" href="/files/" target="_blank"><span class="text"><span class="title">{w().settings_page.open_video_folder}</span></span><span class="chev muted-ico">{icon::external()}</span></a></li>
                    </Show>
                </ul>
            </section>
        </div>
        {move || open.get().map(one)}
    }
}
