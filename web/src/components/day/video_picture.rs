//! A video's picture, around what moved.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::adapters::js;
use crate::adapters::observer::Observer;
use crate::locales::w;
use crate::services::crop::{crop, crop_style};
use domain::Recording;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// A picture of a video: fetched once it comes near the screen, around what moved.
#[component]
pub(crate) fn VidPic(ctx: Ctx, p: Recording) -> impl IntoView {
    let pic = RwSignal::new(None::<String>);
    let el = NodeRef::<leptos::html::Span>::new();
    let viewer = StoredValue::new_local(None::<Observer>);
    let near = RwSignal::new(false);
    Effect::new(move |_| {
        let Some(e) = el.get() else { return };
        let o = js_sys::Object::new();
        js::set(&o, "rootMargin", "50% 0px");
        viewer.set_value(Observer::new("IntersectionObserver", &o, &[&e], move |entries| {
            if entries.iter().any(|x| js::get(&x, "isIntersecting").is_truthy())
                && near.try_get_untracked() == Some(false)
            {
                near.set(true);
            }
        }));
    });
    let style = crop_style(crop(&p));
    // one that still records has none of its own yet: the camera's newest
    let newest = {
        let (camera, none) = (p.camera.clone(), p.open && p.picture.is_none());
        Memo::new(move |_| {
            if none {
                ctx.pics.latest.with(|m| m.get(&camera).map(|x| x.0.clone()))
            } else {
                None
            }
        })
    };
    let hash = p.picture;
    // once near, and once there's a connection to ask
    Effect::new(move |_| {
        ctx.connects.track();
        if !near.get() || pic.with_untracked(Option::is_some) {
            return;
        }
        let Some(h) = hash.clone() else {
            return pic.set(Some(String::new()));
        };
        let Some(c) = ctx.client.get_untracked() else { return };
        spawn_local(async move {
            let u = ctx.pics.url(&c, &h).await;
            pic.try_set(Some(u.unwrap_or_default()));
        });
    });
    view! {
        <span class="shot" class:sk=move || pic.with(Option::is_none) node_ref=el>
            {move || newest.get().or_else(|| pic.get()).map(|u| if u.is_empty() {
                view! { <span class="none">{w().day.no_picture}</span> }.into_any()
            } else {
                view! { <img src=u alt="" style=style.clone() on:error=move |_| pic.set(Some(String::new())) /> }.into_any()
            })}
        </span>
    }
}
