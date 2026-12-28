//! The start page `/`: which home this is, and its two jobs. And, for the camera page too, what to say
//! when nobody answers.

use crate::words::{fill, w};

use leptos::prelude::*;

use crate::setup::SetUp;
use crate::watch::{focus_soon, icon};
use crate::{Banner, Found, Frame, Homes, Tone, campage, net, use_home, util};

/// Kept once a home's own computer answered at this address.
const AT_HOME: &str = "hc_at_home";

/// Can this page use the camera? Browsers allow it only on HTTPS (and on this machine).
pub fn secure_page() -> bool {
    util::get(&util::window().into(), "isSecureContext").as_bool().unwrap_or(true)
}

/// Where "Use this device as a camera" goes: this address's camera page when it can use the
/// camera, else the home computer's secure address, else nowhere.
pub fn camera_href(f: &Found) -> Option<String> {
    if secure_page() { Some(format!("/camera?home_id={}", f.id)) } else { f.secure.as_ref().map(|s| format!("{s}/camera?home_id={}", f.id)) }
}

/// The camera link is the home computer's bare address (self-signed: the browser warns once), not
/// its name (a real certificate).
fn by_address(f: &Found) -> bool {
    let host = f.secure.as_deref().and_then(|u| u.strip_prefix("https://")).and_then(|r| r.split(':').next()).unwrap_or("");
    host.parse::<std::net::Ipv4Addr>().is_ok()
}

pub fn set_title(t: &str) {
    if let Some(d) = util::window().document() {
        d.set_title(t);
    }
}

/// This address is a home computer's, by its last answer.
pub fn at_home() -> bool {
    util::local_get(AT_HOME).as_deref() == Some("1") || !util::others().is_empty()
}

/// Does whoever serves this page answer? While nobody does: true, the strip says so and what to do
/// (not while `hush`), and it is asked again until somebody does.
pub fn follow_answers(homes: Homes, hush: Signal<bool>) -> RwSignal<bool> {
    let frame = expect_context::<Frame>();
    let down = RwSignal::new(false);
    let back = RwSignal::new(false);
    let Homes { searched, reload, .. } = homes;
    let again = Callback::new(move |()| {
        net::forget_me();
        reload.run(());
    });
    Effect::new(move |_| {
        if !searched.get() {
            return;
        }
        leptos::task::spawn_local(async move {
            let me = net::me().await;
            // the page was left meanwhile
            let Some(was) = down.try_get_untracked() else { return };
            if let Ok(me) = me {
                util::local_set(AT_HOME, if me["lan"].as_bool() == Some(true) { "1" } else { "" });
                if was {
                    down.set(false);
                    back.set(true);
                    util::sleep(3_000).await;
                    back.try_set(false);
                }
                return;
            }
            down.set(true);
            util::sleep(5_000).await;
            if down.try_get_untracked() == Some(true) && searched.try_get_untracked() == Some(true) {
                again.run(());
            }
        });
    });
    Effect::new(move |_| {
        frame.banner.set(if hush.get() {
            None
        } else if down.get() {
            let mut b = if at_home() {
                Banner::new(Tone::Danger, w().start_the_home_computer_isnt_answering, w().start_check_that_its_on_and)
            } else {
                Banner::new(Tone::Danger, w().start_cant_connect_right_now, w().start_check_your_internet)
            };
            b.actions.push((w().start_try_now, again));
            Some(b)
        } else {
            back.get().then(|| Banner::new(Tone::Ok, w().start_connected_again, ""))
        });
    });
    on_cleanup(move || frame.banner.set(None));
    down
}

#[component]
pub fn Start() -> impl IntoView {
    let homes = use_home();
    let Homes { found, searched, lan, signed_in, .. } = homes;
    let down = follow_answers(homes, Signal::stored(false));
    let home = move || found.get().into_iter().next();
    Effect::new(move |_| set_title(&home().map_or_else(|| "Old Phone Home Cam".into(), |f| fill(w().title_home, &[("name", &f.name)]))));
    // a new home, seen from the home computer itself
    let new = RwSignal::new(false);
    leptos::task::spawn_local(async move {
        new.try_set(net::me().await.is_ok_and(|m| m["setup"].as_bool() == Some(true)));
    });
    // the camera page was left with its camera on, which stopped it
    let left = RwSignal::new(campage::left());
    view! {
        <div class="start-page">
            {move || left.get().map(|url| view! {
                <div class="notice" role="status">
                    <div class="text"><p class="l1">{w().start_the_camera_on_this_device}</p><p class="l2">{w().start_you_left_its_page}</p></div>
                    <div class="actions">
                        // a full load: the page reads its home from the address
                        <a class="button" rel="external" href=url>{w().start_start_it_again}</a>
                        <button class="secondary" on:click=move |_| { left.set(None); focus_soon("#page-title"); }>{w().ok}</button>
                    </div>
                </div>
            })}
            {move || match (home(), searched.get(), lan.get(), signed_in.get()) {
                _ if down.get() => no_answer().into_any(),
                (Some(f), _, true, _) if new.get() => view! { <SetUp home_id=f.id /> }.into_any(),
                (Some(f), _, true, _) => for_home(&f).into_any(),
                (Some(_), _, false, true) | (None, true, false, true) => at_cloud(&found.get()).into_any(),
                (None, false, _, _) => view! { <h1 id="page-title" tabindex="-1">"Old Phone Home Cam"</h1><p class="lead">{w().start_looking_for_your_home}</p> }.into_any(),
                _ => outside().into_any(),
            }}
        </div>
    }
}

/// One of the page's jobs: where it leads, what it is, what it does.
fn job(href: String, title: &'static str, line: &'static str, more: Option<&'static str>) -> impl IntoView {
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
fn no_answer() -> impl IntoView {
    view! {
        <h1 id="page-title" tabindex="-1">{if at_home() { w().start_your_home } else { "Old Phone Home Cam" }}</h1>
        <ul class="jobs">{job("/watch".into(), w().start_watch_the_cameras, w().start_what_was_seen_last_until, None)}</ul>
    }
}

/// Logged in to the cloud: watching, this device as a camera, and settings.
fn at_cloud(homes: &[Found]) -> impl IntoView {
    // several: every camera is on one page, and the camera page finds out where this device is
    let (title, home_id) = match homes {
        [one] => (one.name.clone(), format!("?home_id={}", one.id)),
        _ => (w().your_cameras.into(), String::new()),
    };
    view! {
        <h1 id="page-title" tabindex="-1" translate="no">{title}</h1>
        <p class="lead">{w().start_youre_logged_in}</p>
        <ul class="jobs">
            {job(format!("/watch{home_id}"), w().start_watch_the_cameras, w().start_live_and_the_videos_of, None)}
            {job(format!("/camera{home_id}"), w().use_as_camera, w().start_it_films_from_where_it, None)}
            {job("/settings".into(), w().settings_title, w().start_your_cameras_videos_and_account, None)}
        </ul>
    }
}

/// On the home computer's own address: the home's name and its two jobs.
fn for_home(f: &Found) -> impl IntoView {
    let camera = camera_href(f).map_or_else(
        || {
            view! {
                <li><div class="job off">
                    <span class="t">{w().use_as_camera}</span>
                    <span class="l">{w().start_not_in_this_browser_yet}</span>
                </div></li>
            }
            .into_any()
        },
        |href| {
            let warns = (!secure_page() && by_address(f)).then_some(w().start_it_opens_the_home_computers);
            job(href, w().use_as_camera, w().start_it_films_from_where_it_2, warns).into_any()
        },
    );
    view! {
        <h1 id="page-title" tabindex="-1" translate="no">{f.name.clone()}</h1>
        <p class="lead">{w().start_youre_on_this_homes_wi}</p>
        <ul class="jobs">
            {job(format!("/watch?home_id={}", f.id), w().start_watch_the_cameras, w().start_live_and_the_videos_of, None)}
            {camera}
        </ul>
    }
}

/// Anywhere else (the cloud's page, not logged in): log in to watch or add a camera, or go on at home.
fn outside() -> impl IntoView {
    view! {
        <h1 id="page-title" tabindex="-1">"Old Phone Home Cam"</h1>
        <p class="lead">{w().start_turn_an_old_phone_into}</p>
        <ul class="jobs">
            {job("/watch".into(), w().start_watch_your_cameras, w().start_log_in_to_see_them, None)}
            {job("/camera".into(), w().use_as_camera, w().start_log_in_and_this_phone, None)}
        </ul>
        <section class="apart">
            <h2>{w().start_no_account}</h2>
            <p>{w().start_at_home_on_the_home}</p>
        </section>
    }
}
