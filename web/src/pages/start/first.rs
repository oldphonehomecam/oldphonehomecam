//! The start page `/`: which home this is, and its two jobs.

use crate::actions::filming::left_camera::left_camera;
use crate::actions::homes::follow_answers::follow_answers;
use crate::actions::state::use_home::{Homes, use_home};
use crate::adapters::me::me;
use crate::adapters::page::{focus_soon, set_title};
use crate::locales::{fill, w};
use crate::pages::start::jobs::{at_cloud, for_home, no_answer, outside};
use crate::pages::start::set_up::SetUp;
use leptos::prelude::*;
use protocol::answers::Me;

#[component]
pub fn Start() -> impl IntoView {
    let homes = use_home();
    let Homes {
        found,
        searched,
        lan,
        signed_in,
        ..
    } = homes;
    let down = follow_answers(homes, Signal::stored(false));
    let home = move || found.get().into_iter().next();
    Effect::new(move |_| {
        set_title(&home().map_or_else(
            || "Old Phone Home Cam".into(),
            |f| fill(w().page.title_home, &[("name", &f.name)]),
        ));
    });
    // a new home, seen from the home computer itself
    let new = RwSignal::new(false);
    leptos::task::spawn_local(async move {
        new.try_set(me().await.is_ok_and(|me| matches!(me, Me::AtHome { setup: true, .. })));
    });
    // the camera page was left with its camera on, which stopped it
    let left = RwSignal::new(left_camera());
    view! {
        <div class="start-page">
            {move || left.get().map(|url| view! {
                <div class="notice" role="status">
                    <div class="text"><p class="l1">{w().start.the_camera_on_this_device}</p><p class="l2">{w().start.you_left_its_page}</p></div>
                    <div class="actions">
                        // a full load: the page reads its home from the address
                        <a class="button" rel="external" href=url>{w().start.start_it_again}</a>
                        <button class="secondary" on:click=move |_| { left.set(None); focus_soon("#page-title"); }>{w().shared.ok}</button>
                    </div>
                </div>
            })}
            {move || match (home(), searched.get(), lan.get(), signed_in.get()) {
                _ if down.get() => no_answer().into_any(),
                (Some(f), _, true, _) if new.get() => view! { <SetUp home_id=f.id /> }.into_any(),
                (Some(f), _, true, _) => for_home(&f).into_any(),
                (Some(_), _, false, true) | (None, true, false, true) => at_cloud(&found.get()).into_any(),
                (None, false, _, _) => view! { <h1 id="page-title" tabindex="-1">"Old Phone Home Cam"</h1><p class="lead">{w().start.looking_for_your_home}</p> }.into_any(),
                _ => outside().into_any(),
            }}
        </div>
    }
}
