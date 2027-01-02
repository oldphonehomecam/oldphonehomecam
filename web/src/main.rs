//! The homecam web app: pick a home (found on this network, or from a link), then use this
//! device as one of its cameras, or watch.

use crate::actions::connection::open_frame::open_frame;
use crate::actions::language::start_language;
use crate::actions::layer::listen;
use crate::adapters::page::window;
use crate::adapters::text_size::measure_text;
use crate::components::route_sync::RouteSync;
use crate::components::top_bar::TopBar;
use crate::components::unsaved::UnsavedDialog;
use crate::locales::w;
use crate::pages::alerts::page::AlertsPage;
use crate::pages::authorize::AuthorizePage;
use crate::pages::camera::page::CameraPage;
use crate::pages::invite::InvitePage;
use crate::pages::link::LinkPage;
use crate::pages::reset::ResetPage;
use crate::pages::settings::first::SettingsPage;
use crate::pages::signup::SignupPage;
use crate::pages::signup_done::SignupDonePage;
use crate::pages::start::first::Start;
use crate::pages::watch::first_page::Watch;

pub(crate) mod actions;
pub(crate) mod adapters;
pub(crate) mod components;
mod locales;
pub(crate) mod models;
pub(crate) mod pages;
pub(crate) mod services;

use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

fn main() {
    start_language();
    console_error_panic_hook::set_once();
    listen();
    // the placeholder the page came with
    if let Some(e) = window().document().and_then(|d| d.get_element_by_id("boot")) {
        e.remove();
    }
    mount_to_body(|| {
        let frame = open_frame();
        measure_text();
        view! {
            <Router>
                <RouteSync />
                <TopBar frame=frame />
                <main>
                    <Routes fallback=|| w().page.route_not_found>
                        <Route path=path!("/") view=Start/>
                        <Route path=path!("/camera") view=CameraPage/>
                        <Route path=path!("/authorize") view=AuthorizePage/>
                        <Route path=path!("/invite") view=InvitePage/>
                        <Route path=path!("/link") view=LinkPage/>
                        <Route path=path!("/signup") view=SignupPage/>
                        <Route path=path!("/signup/done") view=SignupDonePage/>
                        <Route path=path!("/reset") view=ResetPage/>
                        <Route path=path!("/watch") view=Watch/>
                        <Route path=path!("/alerts") view=AlertsPage/>
                        <Route path=path!("/settings") view=SettingsPage/>
                        // what the Android app's tab opens, and older links
                        <Route path=path!("/account") view=SettingsPage/>
                    </Routes>
                </main>
                <UnsavedDialog frame=frame />
                <div class="sr" aria-live="polite">{frame.polite}</div>
                <div class="sr" aria-live="assertive">{frame.assertive}</div>
            </Router>
        }
    });
}
