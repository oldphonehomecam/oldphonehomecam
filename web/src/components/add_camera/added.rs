//! A camera is in.

use crate::actions::day::day_videos::DayVideos;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::adapters::clock;
use crate::adapters::home_clock::midnight;
use crate::adapters::page::focus_soon;
use crate::components::icon;
use crate::components::place::questions::PlaceQuestions;
use crate::locales::{rich, w};
use leptos::prelude::*;
use leptos::task::spawn_local;

/// It's in: how to try it, where it is (when the cloud asks), and its first video when that comes.
#[component]
pub(crate) fn Added(
    home: HomeCtx,
    id: String,
    name: String,
    done: Callback<()>,
    another: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let name = StoredValue::new(name);
    let since = clock::now_ms() - 60_000;
    let d = DayVideos::follow(
        ctx,
        home,
        midnight(clock::now_ms(), &home.info.with_untracked(|s| s.tz.clone())),
    );
    // somebody tapped in this window: that doesn't hold a new video back here
    Effect::new(move |_| {
        if d.news(None) > 0 {
            d.show_news();
        }
    });
    let camera = id.clone();
    let first = Memo::new(move |was: Option<&Option<domain::Recording>>| {
        was.cloned().flatten().or_else(|| {
            d.all.with(|v| {
                v.iter()
                    .rev()
                    .find(|v| v.p.camera == camera && v.p.start >= since && v.p.picture.is_some())
                    .map(|v| v.p.clone())
            })
        })
    });
    let pic = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        let Some(hash) = first.get().and_then(|p| p.picture) else {
            return;
        };
        let Some(c) = ctx.client.get_untracked() else { return };
        spawn_local(async move {
            if let Ok(url) = ctx.pics.url_res(&c, &hash).await {
                pic.try_set(Some(url));
            }
        });
    });
    focus_soon("#added");
    view! {
        <div class="added">
            <h3 id="added" tabindex="-1">{icon::fine()}<span>{rich(w().pair.added_try, |key| (key == "name").then(|| view! { <span translate="no">{name.get_value()}</span> }.into_any()))}</span></h3>
            <PlaceQuestions home=home only=id />
            <div role="status">
                {move || first.with(Option::is_some).then(|| view! {
                    <figure class="first">{move || pic.get().map(|u| view! { <img src=u alt="" /> })}<figcaption>{w().pair.it_works_its_first_video}</figcaption></figure>
                })}
            </div>
            <div class="actions">
                <button type="button" on:click=move |_| done.run(())>{w().pair.done}</button>
                <button type="button" class="secondary" on:click=move |_| another.run(())>{w().pair.add_another}</button>
            </div>
        </div>
    }
}
