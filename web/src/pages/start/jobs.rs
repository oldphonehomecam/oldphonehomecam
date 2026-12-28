//! The start page's jobs, wherever it is opened from.

use crate::actions::homes::camera_address::{by_address, camera_href};
use crate::actions::homes::follow_answers::at_home;
use crate::adapters::page::secure_page;
use crate::components::icon;
use crate::locales::w;
use crate::models::found::Found;
use leptos::prelude::*;

/// One of the page's jobs: where it leads, what it is, what it does.
pub(crate) fn job(href: String, title: &'static str, line: &'static str, more: Option<&'static str>) -> impl IntoView {
    view! {
        <li><a class="job" rel="external" href=href>
            <span class="t">{title}</span>
            <span class="l">{line}</span>
            {more.map(|m| view! { <span class="l">{m}</span> })}
            {icon::next()}
        </a></li>
    }
}

/// Nobody answers (the strip says so): what was seen last can still be looked at.
pub(crate) fn no_answer() -> impl IntoView {
    view! {
        <h1 id="page-title" tabindex="-1">{if at_home() { w().start.your_home } else { "Old Phone Home Cam" }}</h1>
        <ul class="jobs">{job("/watch".into(), w().start.watch_the_cameras, w().start.what_was_seen_last_until, None)}</ul>
    }
}

/// Logged in to the cloud: watching, this device as a camera, and settings.
pub(crate) fn at_cloud(homes: &[Found]) -> impl IntoView {
    // several: every camera is on one page, and the camera page finds out where this device is
    let (title, home_id) = match homes {
        [one] => (one.name.clone(), format!("?home_id={}", one.id)),
        _ => (w().shared.your_cameras.into(), String::new()),
    };
    view! {
        <h1 id="page-title" tabindex="-1" translate="no">{title}</h1>
        <p class="lead">{w().start.youre_logged_in}</p>
        <ul class="jobs">
            {job(format!("/watch{home_id}"), w().start.watch_the_cameras, w().start.live_and_the_videos_of, None)}
            {job(format!("/camera{home_id}"), w().shared.use_as_camera, w().start.it_films_from_where_it, None)}
            {job("/settings".into(), w().settings.title, w().start.your_cameras_videos_and_account, None)}
        </ul>
    }
}

/// On the home computer's own address: the home's name and its two jobs.
pub(crate) fn for_home(f: &Found) -> impl IntoView {
    let camera = camera_href(f).map_or_else(
        || {
            view! {
                <li><div class="job off">
                    <span class="t">{w().shared.use_as_camera}</span>
                    <span class="l">{w().start.not_in_this_browser_yet}</span>
                </div></li>
            }
            .into_any()
        },
        |href| {
            let warns = (!secure_page() && by_address(f)).then_some(w().start.it_opens_the_home_computers);
            job(
                href,
                w().shared.use_as_camera,
                w().start.it_films_from_where_it_2,
                warns,
            )
            .into_any()
        },
    );
    view! {
        <h1 id="page-title" tabindex="-1" translate="no">{f.name.clone()}</h1>
        <p class="lead">{w().start.youre_on_this_homes_wi}</p>
        <ul class="jobs">
            {job(format!("/watch?home_id={}", f.id), w().start.watch_the_cameras, w().start.live_and_the_videos_of, None)}
            {camera}
        </ul>
    }
}

/// Anywhere else (the cloud's page, not logged in): log in to watch or add a camera, or go on at home.
pub(crate) fn outside() -> impl IntoView {
    view! {
        <h1 id="page-title" tabindex="-1">"Old Phone Home Cam"</h1>
        <p class="lead">{w().start.turn_an_old_phone_into}</p>
        <ul class="jobs">
            {job("/watch".into(), w().start.watch_your_cameras, w().start.log_in_to_see_them, None)}
            {job("/camera".into(), w().shared.use_as_camera, w().start.log_in_and_this_phone, None)}
        </ul>
        <section class="apart">
            <h2>{w().start.no_account}</h2>
            <p>{w().start.at_home_on_the_home}</p>
        </section>
    }
}
