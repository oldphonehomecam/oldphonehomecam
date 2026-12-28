//! Beside a control: how saving its choice goes, and the way back.

use crate::actions::saving::change::{Change, Store};
use crate::actions::saving::progress::{ChoiceKind, How};
use crate::actions::saving::saver::Saver;
use crate::components::icon;
use crate::locales::{fill, w};
use leptos::prelude::*;

impl<S: Store> Saver<S> {
    /// Beside a control: how saving its choice goes, and the way back.
    pub(crate) fn note(self, field: u8) -> impl IntoView {
        self.note_and(field, || None)
    }

    /// The same, with something more to do once it's saved.
    pub(crate) fn note_and(
        self,
        field: u8,
        more: impl Fn() -> Option<AnyView> + Send + Sync + 'static,
    ) -> impl IntoView {
        let this = Memo::new(move |_| {
            self.notes
                .with(|v| v.iter().find(|n| n.want.field().0 == field).cloned())
        });
        let again = move || view! { <button type="button" class="quiet" on:click=move |_| self.try_again(field)>{w().shared.try_again}</button> };
        move || {
            let n = this.get()?;
            let what = match n.how {
                How::Saving => view! { <span class="hint">{w().settings.saving}</span> }.into_any(),
                How::Slow => view! { <span>{w().settings.no_answer_yet}</span>{again()} }.into_any(),
                How::Unknown => view! { <span>{w().settings.not_known_if_it_was}</span> }.into_any(),
                How::Failed(why) => view! { <span class="field-error">{why}</span>{again()} }.into_any(),
                How::Saved(later) => {
                    let words = match (n.kind, later) {
                        (ChoiceKind::Asked, _) => w().retention.saved_older_video_is_being.into(),
                        (ChoiceKind::Undo, _) => w().settings.back_as_it_was.into(),
                        (ChoiceKind::Choice, Some(who)) => fill(w().settings.saved_gets_it_when_its, &[("who", &who)]),
                        (ChoiceKind::Choice, None) => w().settings.saved_2.to_string(),
                    };
                    let undo = n.undo.map(|u| view! { <button type="button" class="quiet" on:click=move |_| self.pick(u.clone(), ChoiceKind::Undo)>{w().settings.undo}</button> });
                    view! { <span class="done">{icon::fine()}{words}</span>{undo}{more()} }.into_any()
                }
            };
            Some(view! { <p class="saved">{what}</p> })
        }
    }
}
