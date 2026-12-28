//! Which home this device is in.

use crate::components::icon;
use crate::components::login::whole_page::LoginForm;
use crate::locales::{rich, w};
use crate::models::camera_page::Lacks;
use crate::models::found::Found;
use leptos::prelude::*;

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
        Lacks::Down => view! { <p class="lead">{w().camera_trouble.it_can_start_once_the}</p> }.into_any(),
        Lacks::Login => view! {
            <p>{w().camera_trouble.log_in_first_so_that}</p>
            <LoginForm on_done=logged_in />
            <p class="hint at-home">{w().camera_trouble.no_account_at_home_on}</p>
        }
        .into_any(),
        Lacks::Pick => view! { <h2>{w().camera_page.where_is_this_device}</h2>{pick_home(homes.get())} }.into_any(),
        Lacks::Foreign => view! { <h2>{w().camera_trouble.that_home_isnt_in_this}</h2><p>{w().camera_page.record_for_one_of_yours}</p>{pick_home(homes.get())} }.into_any(),
        Lacks::NoHome => {
            view! { <h2>{w().camera_page.add_your_first_camera_from}</h2><p>{w().camera_page.it_gets_your_home_ready}</p><a class="button" href="/watch">{w().shared.your_cameras}</a> }.into_any()
        }
        Lacks::NotFound => view! { <h2>{w().camera_trouble.this_page_cant_find_your}</h2><p>{w().camera_page.on_this_device_on_the}</p> }.into_any(),
    })
}
