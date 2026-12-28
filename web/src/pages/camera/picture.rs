//! The camera's picture.

use crate::actions::filming::this_camera::ThisCamera;
use crate::actions::wording::reasons::reason;
use crate::locales::{fill, w};
use crate::models::camera_page::Preview;
use crate::models::filming::NoCamera;
use leptos::prelude::*;

impl ThisCamera {
    /// The camera's picture, or why there's none.
    pub(crate) fn stage(self) -> impl IntoView {
        let msg = move || {
            let (t, l) = match self.viewfinder.preview.get() {
                Preview::Opening if self.viewfinder.stuck.get() => (
                    w().camera_trouble.the_camera_hasnt_opened,
                    w().camera_trouble.if_you_chose_allow_try.to_string(),
                ),
                Preview::Opening if self.viewfinder.slow.get() => (
                    w().camera_page.opening_the_camera,
                    w().camera_trouble.if_your_browser_asks_to.to_string(),
                ),
                Preview::Opening | Preview::Showing => return None,
                Preview::No(NoCamera::Blocked) => (
                    w().camera_trouble.cant_use_the_camera,
                    w().camera_trouble.allow_the_camera_for_this.to_string(),
                ),
                Preview::No(NoCamera::Missing) => (
                    w().camera_trouble.no_camera_found,
                    w().camera_trouble.this_device_has_no_camera.to_string(),
                ),
                Preview::No(NoCamera::Busy) => (
                    w().camera_trouble.the_camera_is_busy,
                    w().camera_trouble.another_app_is_using_it.to_string(),
                ),
                Preview::No(NoCamera::Other(e)) => (
                    w().camera_trouble.cant_use_the_camera,
                    fill(w().camera_trouble.preview_error, &[("error", &reason(&e))]),
                ),
                Preview::No(NoCamera::Insecure) => (
                    w().camera_trouble.this_address_cant_use_the,
                    w().camera_trouble.browsers_allow_the_camera_only.to_string(),
                ),
            };
            let insecure = self.viewfinder.preview.get() == Preview::No(NoCamera::Insecure);
            let secure = insecure
                .then(|| {
                    self.home
                        .get()
                        .and_then(|f| crate::actions::homes::camera_address::camera_href(&f))
                })
                .flatten();
            let again = (self.viewfinder.blocked() && !insecure)
                || (self.viewfinder.stuck.get() && self.viewfinder.preview.get() == Preview::Opening);
            Some(view! {
                <div class="msg" id="camera-msg">
                    <span class="t">{t}</span>
                    <span>{l}</span>
                    {again.then(|| view! { <button class="onpic" on:click=move |_| self.show()>{w().shared.try_again}</button> })}
                    {match secure {
                        Some(h) => Some(view! { <a class="button onpic" href=h>{w().camera_trouble.open_the_secure_address}</a> }.into_any()),
                        None if insecure => Some(view! { <span>{w().camera_trouble.this_home_has_none_yet}</span> }.into_any()),
                        None => None,
                    }}
                </div>
            })
        };
        view! {
            <div class="stage camera-stage">
                <video node_ref=self.viewfinder.video class:mirror=move || self.viewfinder.lens.get() == "user" autoplay muted playsinline aria-label=w().camera_page.what_the_camera_sees></video>
                <div class="dim" class:on=move || self.viewfinder.blocked() || (self.viewfinder.slow.get() && self.viewfinder.preview.get() == Preview::Opening)></div>
                {msg}
                <Show when=move || { self.viewfinder.lenses.get() > 1 && !self.on.get() && self.viewfinder.preview.get() == Preview::Showing }>
                    <button class="onpic lens" on:click=move |_| self.switch()>
                        {move || if self.viewfinder.lens.get() == "user" { w().camera_page.switch_to_back_camera } else { w().camera_page.switch_to_front_camera }}
                    </button>
                </Show>
            </div>
        }
    }
}
