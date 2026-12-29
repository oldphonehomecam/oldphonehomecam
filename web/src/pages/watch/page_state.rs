//! The first page's own state, shared by its parts: the screens, its title, its notices, adding.

use crate::actions::checks::open_checks::Checks;
use crate::actions::filming::left_camera::left_camera;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::page::focus_soon;
use crate::locales::w;
use crate::models::want::Want;
use crate::pages::watch::adding::Adding;
use crate::pages::watch::home_lines::Lines;
use crate::pages::watch::screen::Screen;
use leptos::prelude::*;

/// The first page's own state, for its parts.
#[derive(Clone, Copy)]
pub(crate) struct FirstPage {
    pub(crate) ctx: Ctx,
    pub(crate) screen: Screen,
    pub(crate) several: Memo<bool>,
    /// the camera page this device was on, which it left
    pub(crate) left_camera: RwSignal<Option<String>>,
    pub(crate) lines: RwSignal<Vec<(String, Checks)>>,
    pub(crate) title: Signal<String>,
    pub(crate) open: Callback<(HomeCtx, Want)>,
    pub(crate) show: Callback<(HomeCtx, Want)>,
    pub(crate) close_notice: Callback<()>,
    /// "+ Add a camera": to (`home_id`, `home_name`), from what
    pub(crate) add: Callback<(String, String, String)>,
    pub(crate) home_made: Callback<(String, String)>,
}

impl FirstPage {
    /// `open`, `show`: a camera's screen, opened by a tap, or shown for the address.
    pub(crate) fn new(
        ctx: Ctx,
        screen: Screen,
        several: Memo<bool>,
        adding: Adding,
        open: Callback<(HomeCtx, Want)>,
        show: Callback<(HomeCtx, Want)>,
    ) -> Self {
        // came here from this device's running camera page, which stopped it: say so (DESIGN §7)
        let left_camera = RwSignal::new(left_camera());
        // with several homes, a sentence for each at the top of the page: (its id, its checks)
        let lines = Lines::provide();
        let title = Signal::derive(move || {
            ctx.homes.with(|v| {
                if let [one] = v.as_slice() {
                    one.name.clone()
                } else {
                    w().shared.your_cameras.into()
                }
            })
        });
        let close_notice = Callback::new(move |()| {
            screen.notice.set(None);
            focus_soon("#page-title");
        });
        Self {
            ctx,
            screen,
            several,
            left_camera,
            lines,
            title,
            open,
            show,
            close_notice,
            add: Callback::new(move |to| adding.open(to)),
            home_made: adding.to_new_home(ctx),
        }
    }
}
