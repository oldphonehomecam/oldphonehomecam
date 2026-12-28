//! One place where a home keeps video: on or off.

use crate::actions::settings::retention_set::RetentionSet;
use crate::actions::wording::lists::and;
use crate::actions::wording::places::places_question;
use crate::components::switch::Switch;
use crate::locales::{fill, w};
use crate::pages::settings::video_kept::Kept;
use crate::services::retention::places_on;
use leptos::prelude::*;

impl Kept {
    /// Cameras that record straight to the cloud, past the home computer.
    pub(crate) fn only_in_cloud(self) -> Vec<String> {
        let Self { ctx, home, .. } = self;
        let movable = home.meta(ctx).map_or_default(|m| m.movable);
        home.info.with_untracked(|s| {
            s.cameras
                .iter()
                .filter(|c| movable.contains(&c.id) || home.is_cloud_only(ctx))
                .map(|c| c.name.clone())
                .collect()
        })
    }

    /// Turn a place on or off; what deletes video asks first, from the control `sel` finds.
    pub(crate) fn turn(self, i: usize, to: bool, sel: String) {
        let Self {
            ctx,
            s,
            q,
            has_cloud,
            cloud_only,
            keep,
            ..
        } = self;
        let c = RetentionSet::Place(i, to);
        let was = untrack(|| keep.get().places);
        let mut next = was;
        *[&mut next.camera, &mut next.home, &mut next.cloud][i] = to;
        let mut ask = if i == 1 && !to && !next.cloud {
            Some((
                w().retention.this_deletes_all_video_kept.into(),
                (w().retention.delete_and_save, w().settings.saving),
            ))
        } else {
            untrack(|| places_question(ctx, was, next, has_cloud.get(), None))
        };
        if let Some((text, _)) = ask.as_mut().filter(|_| i == 2 && !to) {
            let gone = untrack(|| self.only_in_cloud());
            if !gone.is_empty() && !cloud_only.get_untracked() {
                let template = if crate::locales::lang().one(gone.len() as i64) {
                    w().retention.cloud_only_one
                } else {
                    w().retention.cloud_only_other
                };
                text.push_str(&fill(template, &[("who", &and(&gone))]));
            }
        }
        match ask {
            Some((text, act)) => q.ask(30 + i as u8, text, act, sel, move || {
                s.choose_asked(c.clone());
                q.close();
            }),
            None => s.choose(c),
        }
    }

    /// One place: whether it keeps video, and for how long.
    pub(crate) fn place(self, i: usize) -> impl IntoView {
        let Self { s, q, off, keep, .. } = self;
        let on = Signal::derive(move || keep.with(|k| places_on(k.places)[i]));
        let last = Memo::new(move |_| {
            on.get() && keep.with(|k| (0..3).filter(|&j| places_on(k.places)[j] && self.offered(j)).count() == 1)
        });
        let line = Signal::derive(move || {
            if last.get() {
                w().retention.videos_have_to_be_kept.to_string()
            } else {
                String::new()
            }
        });
        let id = format!("keep-place-{i}");
        let sel = StoredValue::new(format!("#{id}"));
        let set = Callback::new(move |to: bool| self.turn(i, to, sel.get_value()));
        view! {
            <Show when=move || self.offered(i)>
                <Switch id=id.clone() title=Signal::stored(Self::names()[i].to_string()) line=line on=on off=Signal::derive(move || off.get() || last.get()) set=set />
                {q.view(30 + i as u8)}
                {s.note(30 + i as u8)}
                <Show when=move || on.get()>{self.days(i)}</Show>
            </Show>
        }
    }
}
