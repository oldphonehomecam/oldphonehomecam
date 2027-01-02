//! The bar over the pages, and the strip under it.

use crate::actions::filming::left_camera::is_on;
use crate::actions::frame::{Banner, Frame, OwnerCtl, Tone};
use crate::components::icon;
use crate::locales::w;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_navigate};

#[component]
pub(crate) fn TopBar(frame: Frame) -> impl IntoView {
    let navigate = StoredValue::new(use_navigate());
    let click = move |_| {
        if let Some(f) = frame.owner_click.get_untracked() {
            f.run(());
        }
    };
    let nav_guarded = move |href: &'static str| {
        move |e: leptos::ev::MouseEvent| {
            if frame.is_dirty() {
                e.prevent_default();
                frame.guard(move || {
                    navigate.with_value(|nav| nav(href, leptos_router::NavigateOptions::default()));
                });
            }
        }
    };
    // the homes' pages have a header of their own
    let path = use_location().pathname;
    // the camera's page while it's on: leaving it stops the camera
    let filming = move || path.get().trim_end_matches('/') == "/camera" && is_on();
    let name = || view! { <img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam" };
    let show_header = move || {
        !frame.embedded
            && !matches!(
                path.get().trim_end_matches('/'),
                "/watch"
                    | "/alerts"
                    | "/settings"
                    | "/account"
                    | "/reset"
                    | "/link"
                    | "/signup"
                    | "/signup/done"
                    | "/authorize"
                    | "/invite"
            )
    };
    view! {
        <Show when=show_header>
            <header class="topbar" class:embedded=frame.embedded><div class="row">
                {if frame.embedded {
                    view! {
                        <span class="wifi-pill"><i class="dot ok" aria-hidden="true"></i>{w().page.home_wi_fi}</span>
                    }.into_any()
                } else {
                    (move || if filming() {
                        view! { <span class="name">{name()}</span> }.into_any()
                    } else {
                        view! { <A href="/" on:click=nav_guarded("/")>{name()}</A> }.into_any()
                    }).into_any()
                }}
                <div class="owner-ctl">
                    // the app has its own tab for the account's, but none on the home Wi-Fi
                    <Show when=move || !filming() && if frame.lan.get() { frame.owner.get() == OwnerCtl::Owner } else { !frame.embedded && frame.cloud_signed_in.get() }>
                        <A href="/settings" attr:class="nav-link" on:click=nav_guarded("/settings")>{w().settings.title}</A>
                    </Show>
                    {move || match frame.owner.get() {
                    OwnerCtl::None | OwnerCtl::Owner => None,
                    OwnerCtl::LogIn { open } => Some(view! {
                        <button id="owner-btn" class="quiet" aria-expanded=if open { "true" } else { "false" } on:click=click>{w().page.owner_log_in}</button>
                    }),
                }}</div>
            </div></header>
        </Show>
        {move || frame.banner.get().map(banner_strip)}
    }
}

/// The strip under the top bar.
pub(crate) fn banner_strip(b: Banner) -> impl IntoView {
    let (class, sign, role) = match b.tone {
        Tone::Ok => ("banner ok", Some(icon::fine().into_any()), "status"),
        Tone::Warn => ("banner warn", Some(icon::unknown().into_any()), "status"),
        Tone::Danger => ("banner danger", Some(icon::offline().into_any()), "alert"),
        Tone::Info => ("banner info", None, "status"),
    };
    view! {
        <div class=class role=role><div class="row">
            {sign}
            <div class="text">
                <p class="l1">{b.text}</p>
                {(!b.more.is_empty()).then(|| view! { <p class="l2">{b.more}</p> })}
            </div>
            {(!b.actions.is_empty()).then(|| view! {
                <div class="actions">{b.actions.into_iter().map(|(label, f)| view! {
                    <button class="quiet" on:click=move |_| f.run(())>{label}</button>
                }).collect_view()}</div>
            })}
        </div></div>
    }
}
