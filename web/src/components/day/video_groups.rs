//! The parts of a day's list: an hour, none, and what is missing.

use crate::actions::wording::days::day_label;
use crate::actions::wording::lists::and;
use crate::actions::wording::times::{hour_label, since};
use crate::adapters::page::focus_soon;
use crate::components::day::video_card::VidCard;
use crate::components::day::videos::VideoList;
use crate::locales::{fill, w};
use leptos::prelude::*;

impl VideoList {
    /// Whose videos may be missing: "Bedroom has been offline since 10:24".
    pub(crate) fn missing(self) -> Vec<String> {
        let Self { d, camera, .. } = self;
        if self.said || !d.is_today() || !d.ctx.connected.get() || d.home.offline() {
            return vec![];
        }
        let tz = d.tz();
        d.home.info.with(|s| {
            let off = s.cameras.iter().filter(|c| {
                !c.pending
                    && !c.online
                    && !c.settings.retired
                    && c.seen > 0
                    && camera.with(|x| x.as_ref().is_none_or(|x| *x == c.id))
            });
            off.map(|c| {
                fill(
                    w().day.nothing_from_since_its_offline,
                    &[("name", &c.name), ("time", &since(c.seen, &tz))],
                )
            })
            .collect::<Vec<_>>()
        })
    }

    /// The cameras whose videos didn't load.
    pub(crate) fn failed(self) -> Option<impl IntoView> {
        let Self { d, camera, .. } = self;
        let names: Vec<String> = d.failed.with(|f| {
            f.iter()
                .filter(|id| camera.with(|c| c.as_ref().is_none_or(|c| c == *id)))
                .map(|id| d.name_of(id))
                .collect()
        });
        (!names.is_empty()).then(|| {
            view! {
                <p class="listnote">{fill(w().day.the_videos_of_didnt_load, &[("name", &and(&names))])}<button class="quiet" on:click=move |_| d.read(true)>{w().shared.try_again}</button></p>
            }
        })
    }

    pub(crate) fn empty(self) -> impl IntoView {
        let Self { d, camera, all, .. } = self;
        let day = day_label(d.day.get(), &d.tz(), d.ctx.now.get(), true);
        let from = camera.get().map(|c| d.name_of(&c));
        let title = match (&from, d.is_today()) {
            (Some(n), true) => fill(w().day.no_videos_from_yet_today, &[("n", &n)]),
            (None, true) => w().day.no_videos_yet_today.into(),
            (Some(n), false) => fill(w().day.no_videos_from_on, &[("n", &n), ("day", &day)]),
            (None, false) => fill(w().day.no_videos_on, &[("day", &day)]),
        };
        let line = if d.is_today() {
            w().day.a_video_is_kept_when
        } else {
            w().day.nothing_moved_or_they_were
        };
        view! {
            <div class="empty">
                <h3 id="list-empty" tabindex="-1">{title}</h3>
                <p>{line}</p>
                {from.is_some().then(|| view! { <button class="secondary" on:click=move |_| all.run(())>{w().day.all_cameras}</button> })}
            </div>
        }
    }

    /// An hour of the list, or the whole of a day with few videos.
    pub(crate) fn group(self, hour: Option<usize>) -> impl IntoView {
        let Self {
            d,
            playing,
            open,
            place,
            list,
            ..
        } = self;
        let g = Memo::new(move |_| list.with(|l| l.iter().find(|g| g.hour == hour).cloned()));
        let more = move || g.with(|g| g.as_ref().map_or(0, |g| g.more));
        let show = move || g.with(|g| g.as_ref().map_or_default(|g| g.shown.clone()));
        view! {
            <section class="hour" id=hour.map(|h| format!("hour-{h}"))>
                {hour.map(|h| view! {
                    <h3>
                        <span>{move || hour_label(h)}</span>
                        {move || (more() > 0).then(|| view! {
                            <button class="quiet" aria-label=fill(w().day.more_from, &[("value", &more()), ("time", &hour_label(h))]) on:click=move |_| { d.open_hour(h); focus_soon(format!("#hour-{h} .vid")); }>{fill(w().day.more, &[("value", &more())])}</button>
                        })}
                    </h3>
                })}
                <div class="vids">
                    <For each=show key=|v| (v.p.camera.clone(), v.p.id.clone(), v.p.rev, v.p.open) let:v>
                        <VidCard d=d v=v place=place playing=playing open=open />
                    </For>
                </div>
            </section>
        }
    }
}
