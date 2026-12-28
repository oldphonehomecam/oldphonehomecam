//! Under a choice: how it was saved, here and for all.

use crate::actions::saving::change::Change;
use crate::actions::saving::progress::{ChoiceKind, ChoiceNote};
use crate::actions::settings::camera_set::CameraSet;
use crate::actions::wording::lists::and;
use crate::components::icon;
use crate::locales::{fill, w};
use crate::pages::camera_settings::for_all::{All, ForAll};
use leptos::prelude::*;

impl ForAll {
    /// Under a choice: how it was saved, here and for all.
    pub(crate) fn note(self, field: u8) -> impl IntoView {
        let s = self.f.s;
        let mine = move || s.notes.with(|v| v.iter().find(|n| n.want.field().0 == field).cloned());
        // another choice begins anew
        let want = Memo::new(move |_| mine().filter(|n| n.kind != ChoiceKind::Undo).map(|n| n.want));
        Effect::new(move |was: Option<()>| {
            if want.get().is_some() && was.is_some() {
                self.how.set(All::Idle);
                self.before.set_value(vec![]);
            }
        });
        let offer = move || {
            let c = want.get()?;
            let cameras = self.cameras(&c);
            let n = cameras.len();
            (n > 1 && cameras.iter().any(|c| !c.2)).then(|| {
                let words = if n == 2 {
                    w().settings.use_for_both_cameras.into()
                } else {
                    fill(w().settings.use_for_all_cameras, &[("n", &n)])
                };
                view! { <button type="button" class="quiet" on:click=move |_| self.give(&c)>{words}</button> }
                    .into_any()
            })
        };
        let all = move || match self.how.get() {
            All::Idle => None,
            All::Doing => {
                Some(view! { <p class="saved"><span class="hint">{w().settings.saving_for_all}</span></p> }.into_any())
            }
            All::Undone => Some(
                view! { <p class="saved"><span class="done">{icon::fine()}{w().settings.back_as_they_were}</span></p> }
                    .into_any(),
            ),
            All::Done(n, missing) => Some(self.done(n, &missing, untrack(mine))),
        };
        view! {
            <Show when=move || self.how.with(|h| *h == All::Idle) fallback=all>{s.note_and(field, offer)}</Show>
        }
    }

    /// `n` cameras have it, these didn't answer; `own`: this camera's own choice.
    pub(crate) fn done(self, n: usize, missing: &[String], own: Option<ChoiceNote<CameraSet>>) -> AnyView {
        let (again, undo) = (own.as_ref().map(|n| n.want.clone()), own.and_then(|n| n.undo));
        let words = if missing.is_empty() {
            view! { <span class="done">{icon::fine()}{fill(w().settings.saved_for_all_cameras, &[("n", &n)])}</span> }
                .into_any()
        } else {
            view! { <span class="field-error">{fill(w().settings.done_on_no_answer, &[("n", &n), ("value", &and(missing))])}</span> }.into_any()
        };
        view! {
            <p class="saved">
                {words}
                {(!missing.is_empty() && n > 0).then_some(again).flatten().map(|c| view! { <button type="button" class="quiet" on:click=move |_| self.give(&c)>{w().shared.try_again}</button> })}
                {(n > 0).then(|| view! { <button type="button" class="quiet" on:click=move |_| self.undo(undo.clone())>{w().settings.undo}</button> })}
            </p>
        }
        .into_any()
    }
}
