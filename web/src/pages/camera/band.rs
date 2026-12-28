//! What the camera does, to be read from across the room.

use crate::actions::filming::this_camera::ThisCamera;
use crate::adapters::page;
use crate::adapters::page::focus_soon;
use crate::components::icon;
use crate::locales::w;
use crate::models::camera_page::{Does, OffNote};
use crate::models::filming::Conn;
use leptos::prelude::*;
use protocol::Reason;

impl ThisCamera {
    /// What the camera does, to be read from across the room.
    pub(crate) fn band(self) -> impl IntoView {
        let does = Memo::new(move |_| self.does());
        let second = Memo::new(move |_| self.second());
        let action = move || {
            match (self.off_note.get().filter(|_| !self.on.get()), self.status.conn.get()) {
            (Some(OffNote::NotIn { .. }), _) if self.signed_in.get() => Some(view! { <button on:click=move |_| self.start(true)>{w().camera_trouble.add_it_again}</button> }.into_any()),
            (Some(OffNote::NotIn { .. }), _) => Some(
                view! {
                    <Show when=move || !self.joining.get()>
                        <button on:click=move |_| { self.joining.set(true); focus_soon("#owner-pw"); }>{w().camera_trouble.log_in_and_add_it}</button>
                    </Show>
                }
                .into_any(),
            ),
            // it comes back on by itself
            (_, Conn::Refused(Reason::OtherVersion)) => {
                Some(view! { <button on:click=|_| { let _ = page::window().location().reload(); }>{w().camera_trouble.load_it_again}</button> }.into_any())
            }
            _ => None,
        }
        };
        view! {
            <Show when=move || self.on.get() || self.off_note.with(Option::is_some)>
                <section class="band" class:rec=move || does.get() == Does::Recording class:not=move || does.get() == Does::Nothing aria-label=w().camera_page.what_the_camera_does>
                    {move || match does.get() {
                        Does::Nothing => icon::offline().into_any(),
                        _ => view! { <svg class="eye" viewBox="0 0 52 52" aria-hidden="true"><circle class="ball" cx="26" cy="26" r="26" /><circle class="iris" cx="26" cy="26" r="14" /><circle class="glint" cx="34" cy="17" r="6" /></svg> }.into_any(),
                    }}
                    <div role="status">
                        <p class="big">{move || match does.get() { Does::On => w().camera_page.on, Does::Recording => w().camera_page.recording, Does::Nothing => w().camera_page.not_recording }}</p>
                        <p class="why">{move || second.with(|s| s.0).then(icon::todo)}<span>{move || second.with(|s| s.1.clone())}</span></p>
                    </div>
                    {action}
                </section>
            </Show>
        }
    }

    /// Who is there, and who could be.
    pub(crate) fn who(self) -> impl IntoView {
        let s = self.status;
        let there = move || match (s.speaking.get(), s.live.get()) {
            (true, _) => w().camera_page.someone_is_speaking_to_you,
            (_, true) => w().camera_page.someone_is_watching_live,
            _ => "",
        };
        view! {
            <div class="who">
                <p class="there" role="status">{there}</p>
                <Show when=move || s.needs_tap.get()>
                    <p class="tap"><span>{w().camera_page.someone_spoke_to_you_but}</span>
                        <button class="secondary" on:click=move |_| s.needs_tap.set(false)>{w().camera_page.let_it_speak}</button></p>
                </Show>
                <p>{move || if self.lan.get() { w().camera_trouble.anyone_on_this_wi_fi } else { w().camera_trouble.only_people_with_the_password }}</p>
            </div>
        }
    }
}
