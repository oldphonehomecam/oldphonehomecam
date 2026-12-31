//! Which home this device is in.

use crate::components::icon;
use crate::components::login::whole_page::LoginForm;
use crate::components::setup_paths::{PathKind, SetupPaths};
use crate::locales::{rich, w};
use crate::models::camera_page::Lacks;
use leptos::prelude::*;
use protocol::answers::Found;

/// The homes to pick from. Full loads: the page reads its home from the address as it opens.
pub(crate) fn pick_home(homes: Vec<Found>) -> impl IntoView {
    view! {
        <ul class="jobs">
            {homes.into_iter().map(|h| view! {
                <li><a class="job" rel="external" href=format!("/camera?home_id={}", h.id)><span class="t" translate="no">{h.name}</span>{icon::next()}</a></li>
            }).collect_view()}
        </ul>
    }
}

/// The other places this device may be in: the one shown was found by its Wi-Fi, or picked.
pub(crate) fn elsewhere(home_id: &str, homes: Vec<Found>) -> Option<impl IntoView + use<>> {
    let others: Vec<_> = homes.into_iter().filter(|h| h.id != home_id).collect();
    (!others.is_empty()).then(|| {
        view! {
            <p class="elsewhere">{rich(w().camera_trouble.elsewhere, |key| (key == "homes").then(|| {
                others.iter().map(|h| view! { <a rel="external" translate="no" href=format!("/camera?home_id={}", h.id)>{h.name.clone()}</a>" " }).collect_view().into_any()
            }))}</p>
        }
    })
}

/// What stands on the page while there is no home to record for.
pub(crate) fn no_home_yet(
    lacks: Memo<Option<Lacks>>,
    homes: ReadSignal<Vec<Found>>,
    logged_in: Callback<()>,
) -> Option<AnyView> {
    let l = lacks.get()?;
    Some(match l {
        Lacks::Searching => view! { <p class="lead">{w().camera_page.looking_for_your_home}</p> }.into_any(),
        Lacks::Down => view! { <p class="lead">{w().camera_trouble.waits_for_home}</p> }.into_any(),
        Lacks::Login => view! {
            <p>{w().camera_trouble.log_in_to_join}</p>
            <LoginForm on_done=logged_in />
            <p class="hint at-home">{w().camera_trouble.no_account_hint}</p>
        }
        .into_any(),
        Lacks::Pick => view! { <h2>{w().camera_page.where_is_this_device}</h2>{pick_home(homes.get())} }.into_any(),
        Lacks::Foreign => view! { <h2>{w().camera_trouble.home_not_in_account}</h2><p>{w().camera_page.home_not_in_account_hint}</p>{pick_home(homes.get())} }.into_any(),
        Lacks::NoHome => view! {
            <h2>{w().camera_page.first_camera_hint}</h2>
            <p>{w().camera_page.first_camera_detail}</p>
            <SetupPaths kind=PathKind::NoHome hide_hint=true />
            <div class="actions"><a class="button quiet" href="/watch">{w().shared.your_cameras}</a></div>
        }
        .into_any(),
        Lacks::NotFound => view! { <h2>{w().camera_trouble.home_not_found}</h2><p>{w().camera_page.home_not_found_hint}</p> }.into_any(),
    })
}
