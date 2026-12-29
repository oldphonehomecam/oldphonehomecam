//! What the server made of the shown day: the one kept here at once, then read again; and the day
//! marked seen.

use crate::actions::recap::read_recap::{kept_recap, read_recap, seen_key};
use crate::adapters::storage;
use crate::pages::recap::shown_day::ShownDay;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl ShownDay {
    /// Follow the day's recap as the day or the connection changes.
    pub(crate) fn follow_recap(self) {
        let Self {
            ctx,
            recaps,
            home,
            day,
            d,
            recap,
            ..
        } = self;
        Effect::new(move |_| {
            ctx.connects.track();
            let (day, home_id) = (day.get(), home.info.with_untracked(|s| s.id.clone()));
            let today = d.is_today();
            if !today && storage::local_get(&seen_key(&home_id)).is_none_or(|was| was < day) {
                storage::local_set(&seen_key(&home_id), &day);
            }
            if recap.with_untracked(|r| r.as_ref().is_none_or(|r| r.day != day)) {
                recap.set(kept_recap(&home_id, &day));
            }
            if today {
                return;
            }
            spawn_local(async move {
                // an older home computer, or none that sums up its days: nothing is said
                let Ok(r) = read_recap(ctx, home_id, day.clone()).await else {
                    return;
                };
                if day
                    == recaps
                        .open
                        .with_untracked(|o| o.as_ref().map(|o| o.1.clone()))
                        .unwrap_or_default()
                    && recap.try_with_untracked(|was| *was != r) == Some(true)
                {
                    recap.set(r);
                }
            });
        });
    }
}
