//! Putting a camera away, or removing it.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::settings::camera_set::{CameraSet, REMOVE};
use crate::actions::settings::camera_store::camera_ref;
use crate::actions::settings::gone::Gone;
use crate::actions::wording::setting_errors::why;
use crate::components::switch::Switch;
use crate::locales::{fill, w};
use crate::models::failure::Failure;
use crate::pages::camera_settings::layout::CameraForm;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Action;

pub(crate) fn put_away(f: CameraForm) -> impl IntoView {
    view! {
        <Switch id="cs-away" title=Signal::stored(w().camera_settings.put_away_2.to_string()) line=Signal::stored(w().retention.keeps_its_videos_and_isnt.to_string())
            on=f.s.get(|v| v.1.retired) off=f.off set=Callback::new(move |on| f.s.choose(CameraSet::Away(on))) />
        {f.s.note(7)}
    }
}

pub(crate) fn remove_row(f: CameraForm, gone: Callback<Gone>) -> impl IntoView {
    let CameraForm { ctx, q, .. } = f;
    let act = move || {
        let Some(c) = ctx.client.get_untracked() else {
            return q.err.set(why(&Failure::Unreachable));
        };
        let (home_id, id, name) = (
            f.home.info.with_untracked(|s| s.id.clone()),
            f.id.get_value(),
            f.name.get_untracked(),
        );
        q.busy.set(true);
        q.err.set(String::new());
        spawn_local(async move {
            match c
                .act(Action::RemoveCamera {
                    camera: camera_ref(&c, &home_id, &id),
                })
                .await
            {
                Ok(()) => q.close_then(move || gone.run(Gone::Removed(name.clone()))),
                Err(e) => {
                    q.busy.try_set(false);
                    q.err.try_set(why(&e));
                }
            }
        });
    };
    let ask = move |_| {
        let template = if f.s.stored.with_untracked(|v| v.1.retired) {
            w().camera_settings.remove_camera
        } else {
            w().camera_settings.remove_camera_keep
        };
        let text = fill(template, &[("name", &f.name.get_untracked())]);
        q.ask(
            REMOVE,
            text,
            (w().camera_settings.remove, w().camera_settings.removing),
            "#cs-remove".into(),
            act,
        );
    };
    view! {
        <Show when=move || !q.is_at(REMOVE)>
            <button type="button" class="bare srow away" id="cs-remove" disabled=f.off on:click=ask><span class="text"><span class="title">{w().camera_settings.remove_this_camera}</span></span></button>
        </Show>
        {q.view(REMOVE)}
    }
}
