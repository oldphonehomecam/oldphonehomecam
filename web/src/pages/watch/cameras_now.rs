//! A home's cameras on its first page, each in its place by name: those in use, and those put away.

use domain::HomeInfo;
use leptos::prelude::*;

/// A home's cameras on its first page: those in use, and those put away.
#[derive(Clone, Copy)]
pub(crate) struct CamerasNow {
    pub(crate) used: Memo<Vec<String>>,
    pub(crate) away: Memo<Vec<String>>,
    pub(crate) show_away: RwSignal<bool>,
    pub(crate) any: Memo<bool>,
}

impl CamerasNow {
    pub(crate) fn new(info: Memo<HomeInfo>) -> Self {
        // each in its place, by name: people find a camera by where it is
        let order = Memo::new(move |_| {
            info.with(|s| {
                let mut v: Vec<_> = s
                    .cameras
                    .iter()
                    .filter(|c| !c.pending)
                    .map(|c| (c.name.to_lowercase(), c.id.clone(), c.settings.retired))
                    .collect();
                v.sort();
                v
            })
        });
        let used =
            Memo::new(move |_| order.with(|v| v.iter().filter(|c| !c.2).map(|c| c.1.clone()).collect::<Vec<_>>()));
        let away =
            Memo::new(move |_| order.with(|v| v.iter().filter(|c| c.2).map(|c| c.1.clone()).collect::<Vec<_>>()));
        let show_away = RwSignal::new(false);
        let any = Memo::new(move |_| order.with(|v| !v.is_empty()));
        Self {
            used,
            away,
            show_away,
            any,
        }
    }
}
