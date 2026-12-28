//! The camera page while the camera is on.

use crate::actions::filming::this_camera::ThisCamera;
use crate::actions::wording::refusals::refusal;
use crate::actions::wording::this_camera::{mb, power_words};
use crate::components::icon;
use crate::locales::{fill, w};
use crate::models::filming::Conn;
use leptos::prelude::*;

impl ThisCamera {
    /// On: battery or heat, when there's something to do; and the details.
    pub(crate) fn on_view(self) -> impl IntoView {
        let s = self.status;
        let power = move || {
            let p = s.power.get();
            let line = if p.low() {
                fill(
                    w().camera_trouble.low_battery,
                    &[("battery", &p.battery.unwrap_or_default())],
                )
            } else if p.hot {
                w().camera_trouble.this_device_is_hot_so.into()
            } else if p.saver {
                return Some(view! { <p class="power">{w().camera_trouble.it_runs_on_its_battery}</p> }.into_any());
            } else {
                return None;
            };
            Some(view! { <p class="power warn" role="status">{icon::todo()}<span>{line}</span></p> }.into_any())
        };
        view! {
            {power}
            <p class="hint">{w().camera_page.keep_this_page_open_and}</p>
            {self.details_fold()}
        }
    }

    pub(crate) fn details_fold(self) -> impl IntoView {
        let s = self.status;
        let open = self.details;
        view! {
            <button class="quiet" aria-expanded=move || open.get().to_string() aria-controls="camera-details" on:click=move |_| open.update(|d| *d = !*d)>
                {move || if open.get() { w().camera_page.details } else { w().camera_page.details_2 }}
            </button>
            <Show when=move || open.get()>
                <dl class="facts" id="camera-details">
                    <dt>{w().camera_page.home}</dt>
                    <dd>{move || {
                        let to = if self.lan.get() { w().camera_page.the_home_computer } else { w().camera_page.the_cloud };
                        match s.conn.get() {
                            Conn::In(h) => fill(w().camera_page.sending_to, &[("h", &h)]),
                            Conn::Waiting => w().camera_page.waiting_to_be_added.into(),
                            Conn::Away => fill(w().camera_trouble.cant_reach_trying_again, &[("to", &to)]),
                            Conn::Refused(e) => fill(w().camera_trouble.refused_by, &[("to", &to), ("e", &refusal(&e, w()))]),
                            Conn::Looking | Conn::Off => w().camera_page.connecting.into(),
                        }
                    }}</dd>
                    <dt>{w().camera_page.videos_since_it_started}</dt>
                    <dd>{move || s.recordings.get()}</dd>
                    <dt>{w().camera_page.waiting_to_be_sent}</dt>
                    <dd>{move || match s.outbox.get() { (_, 0) => w().camera_page.nothing.to_string(), (_, b) => mb(b) }}</dd>
                    <dt>{w().camera_page.picture}</dt>
                    <dd>{move || { let v = s.video.get(); if v.is_empty() { w().camera_page.not_known_yet.to_string() } else { v.replace('×', " × ") } }}</dd>
                    <Show when=move || s.power.get() != domain::Power::default()>
                        <dt>{w().camera_page.power}</dt>
                        <dd>{move || power_words(s.power.get())}</dd>
                    </Show>
                </dl>
            </Show>
        }
    }
}
