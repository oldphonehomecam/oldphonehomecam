//! The start page `/`: which home this is, and its two jobs. And, for the camera page too, what to say
//! when nobody answers.

use leptos::prelude::*;

use crate::setup::SetUp;
use crate::watch::{focus_soon, icon};
use crate::{Banner, Found, Frame, Sites, Tone, campage, net, use_site, util};

/// Kept once a home's own computer answered at this address.
const AT_HOME: &str = "hc_at_home";

/// Can this page use the camera? Browsers allow it only on HTTPS (and on this machine).
pub fn secure_page() -> bool {
    util::get(&util::window().into(), "isSecureContext").as_bool().unwrap_or(true)
}

/// Where "Use this device as a camera" goes: this address's camera page when it can use the
/// camera, else the home computer's secure address, else nowhere.
pub fn camera_href(f: &Found) -> Option<String> {
    if secure_page() { Some(format!("/camera?site={}", f.id)) } else { f.secure.as_ref().map(|s| format!("{s}/camera?site={}", f.id)) }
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
pub fn follow_answers(sites: Sites, hush: Signal<bool>) -> RwSignal<bool> {
    let frame = expect_context::<Frame>();
    let down = RwSignal::new(false);
    let back = RwSignal::new(false);
    let Sites { searched, reload, .. } = sites;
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
                Banner::new(Tone::Danger, "The home computer isn't answering.", "Check that it's on and connected to the Wi-Fi.")
            } else {
                Banner::new(Tone::Danger, "Can't connect right now.", "Check your internet.")
            };
            b.actions.push(("Try now", again));
            Some(b)
        } else {
            back.get().then(|| Banner::new(Tone::Ok, "Connected again.", ""))
        });
    });
    on_cleanup(move || frame.banner.set(None));
    down
}

#[component]
pub fn Start() -> impl IntoView {
    let sites = use_site();
    let Sites { found, searched, lan, signed_in, .. } = sites;
    let down = follow_answers(sites, Signal::stored(false));
    let home = move || found.get().into_iter().next();
    Effect::new(move |_| set_title(&home().map_or_else(|| "Old Phone Home Cam".into(), |f| format!("{} · Old Phone Home Cam", f.name))));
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
                    <div class="text"><p class="l1">"The camera on this device is off."</p><p class="l2">"You left its page."</p></div>
                    <div class="actions">
                        // a full load: the page reads its home from the address
                        <a class="button" rel="external" href=url>"Start it again"</a>
                        <button class="secondary" on:click=move |_| { left.set(None); focus_soon("#page-title"); }>"OK"</button>
                    </div>
                </div>
            })}
            {move || match (home(), searched.get(), lan.get(), signed_in.get()) {
                _ if down.get() => no_answer().into_any(),
                (Some(f), _, true, _) if new.get() => view! { <SetUp site=f.id /> }.into_any(),
                (Some(f), _, true, _) => for_home(&f).into_any(),
                (Some(_), _, false, true) | (None, true, false, true) => at_cloud(&found.get()).into_any(),
                (None, false, _, _) => view! { <h1 id="page-title" tabindex="-1">"Old Phone Home Cam"</h1><p class="lead">"Looking for your home…"</p> }.into_any(),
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
        <h1 id="page-title" tabindex="-1">{if at_home() { "Your home" } else { "Old Phone Home Cam" }}</h1>
        <ul class="jobs">{job("/watch".into(), "Watch the cameras", "What was seen last, until the connection is back.", None)}</ul>
    }
}

/// Logged in to the cloud: watching, this device as a camera, and settings.
fn at_cloud(homes: &[Found]) -> impl IntoView {
    // several: every camera is on one page, and the camera page finds out where this device is
    let (title, site) = match homes {
        [one] => (one.name.clone(), format!("?site={}", one.id)),
        _ => ("Your cameras".into(), String::new()),
    };
    view! {
        <h1 id="page-title" tabindex="-1" translate="no">{title}</h1>
        <p class="lead">"You're logged in."</p>
        <ul class="jobs">
            {job(format!("/watch{site}"), "Watch the cameras", "Live, and the videos of each day.", None)}
            {job(format!("/camera{site}"), "Use this device as a camera", "It films from where it stands, and sends its videos to the cloud.", None)}
            {job("/settings".into(), "Settings", "Your cameras, videos and account.", None)}
        </ul>
    }
}

/// On the home computer's own address: the home's name and its two jobs.
fn for_home(f: &Found) -> impl IntoView {
    let camera = camera_href(f).map_or_else(
        || {
            view! {
                <li><div class="job off">
                    <span class="t">"Use this device as a camera"</span>
                    <span class="l">"Not in this browser yet: it needs a secure address, and this home has none. An old Android phone with our app can be a camera now."</span>
                </div></li>
            }
            .into_any()
        },
        |href| {
            let warns = (!secure_page() && by_address(f)).then_some("It opens the home computer's secure address. The browser warns about it once.");
            job(href, "Use this device as a camera", "It films from where it stands, for this home.", warns).into_any()
        },
    );
    view! {
        <h1 id="page-title" tabindex="-1" translate="no">{f.name.clone()}</h1>
        <p class="lead">"You're on this home's Wi-Fi."</p>
        <ul class="jobs">
            {job(format!("/watch?site={}", f.id), "Watch the cameras", "Live, and the videos of each day.", None)}
            {camera}
        </ul>
    }
}

/// Anywhere else (the cloud's page, not logged in): log in to watch or add a camera, or go on at home.
fn outside() -> impl IntoView {
    view! {
        <h1 id="page-title" tabindex="-1">"Old Phone Home Cam"</h1>
        <p class="lead">"Turn an old phone into a home security camera."</p>
        <ul class="jobs">
            {job("/watch".into(), "Watch your cameras", "Log in to see them live, and the videos of each day.", None)}
            {job("/camera".into(), "Use this device as a camera", "Log in, and this phone or computer joins your home.", None)}
        </ul>
        <section class="apart">
            <h2>"No account?"</h2>
            <p>"At home, on the home Wi-Fi, open the home computer's page. Watching and adding cameras needs no account there."</p>
        </section>
    }
}
