//! Action buttons for accounts without a paid cloud plan: easier cloud setup or free local home setup.

use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::android;
use crate::locales::w;
use leptos::prelude::*;
use leptos_router::components::A;

const INSTALL_URL: &str = "https://oldphonehomecam.com/install/";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PathKind {
    /// On `/watch` or `/camera` with no home yet (or `NoCloud`).
    NoHome,
    /// In the "Add a camera" flow (`FirstCamera`, `AddCameraModal`, `CloudSteps`).
    AddCamera,
}

/// A linked home computer's local page address, when known from its health check.
pub(crate) fn home_lan_url(home: HomeCtx) -> Signal<Option<String>> {
    Signal::derive(move || {
        home.health.with(|h| {
            h.as_ref().and_then(|h| {
                h.lan
                    .iter()
                    .find(|u| u.starts_with("http://"))
                    .or_else(|| h.lan.first())
                    .cloned()
            })
        })
    })
}

/// Next actions for both happy paths: easier cloud setup (`/signup`, browser only) and free local
/// home setup (home computer's own page or the install guide, plus `/link` when helpful).
#[component]
pub(crate) fn SetupPaths(
    kind: PathKind,
    #[prop(optional)] read_only: bool,
    #[prop(optional)] can_link: bool,
    #[prop(optional)] lan_url: Option<Signal<Option<String>>>,
    #[prop(optional)] hide_hint: bool,
) -> impl IntoView {
    let in_app = android::in_app();
    let cloud_label = if read_only {
        w().pair.start_cloud_plan
    } else {
        w().pair.start_cloud_plan_free
    };
    let local_class = if in_app { "button" } else { "button secondary" };
    let hint = move || {
        let has_lan = lan_url.is_some_and(|u| u.with(Option::is_some));
        match (kind, in_app, read_only, has_lan) {
            (PathKind::NoHome, true, true, _) => w().pair.choose_home_setup_app,
            (PathKind::NoHome, true, false, _) => w().watch.install_home_computer_hint,
            (PathKind::NoHome, false, true, _) => w().pair.choose_home_setup_ended,
            (PathKind::NoHome, false, false, _) => w().pair.choose_home_setup,
            (PathKind::AddCamera, true, _, true) => w().pair.add_camera_paths_lan_app,
            (PathKind::AddCamera, true, _, false) => w().pair.add_camera_paths_install_app,
            (PathKind::AddCamera, false, _, true) => w().pair.add_camera_paths_lan,
            (PathKind::AddCamera, false, _, false) => w().pair.add_camera_paths_install,
        }
    };
    view! {
        {(!hide_hint).then(|| view! { <p>{hint}</p> })}
        <div class="actions">
            {(!in_app).then(|| view! { <A href="/signup" attr:class="button">{cloud_label}</A> })}
            {move || match lan_url.and_then(|u| u.get()) {
                Some(url) => view! {
                    <a href=url target="_blank" rel="noopener" class=local_class>{w().pair.open_home_computer}</a>
                    <a href=INSTALL_URL target="_blank" rel="noopener" class="button quiet">{w().pair.install_guide}</a>
                }.into_any(),
                None => view! {
                    <a href=INSTALL_URL target="_blank" rel="noopener" class=local_class>{w().pair.set_up_home_computer}</a>
                }.into_any(),
            }}
            {can_link.then(|| view! { <A href="/link" attr:class="button quiet">{w().link.link_home}</A> })}
        </div>
    }
}
