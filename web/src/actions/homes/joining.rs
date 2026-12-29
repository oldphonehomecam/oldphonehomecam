//! A camera that asks to join: what the owner's answer needs, and why it can't be given now.

use crate::actions::layer::Layer;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::page::focus_soon;
use crate::locales::w;
use crate::models::join_stage::JoinStage;
use leptos::prelude::*;

/// A camera that asks to join, and the owner's answer.
#[derive(Clone, Copy)]
pub(crate) struct Joining {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    pub(crate) stage: RwSignal<JoinStage>,
    pub(crate) busy: RwSignal<bool>,
    pub(crate) err: RwSignal<String>,
    pub(crate) ask: Layer,
    pub(crate) name: Memo<String>,
    pub(crate) id: StoredValue<String>,
}

impl Joining {
    pub(crate) fn new(ctx: Ctx, home: HomeCtx, id: String) -> Self {
        let stage = RwSignal::new(JoinStage::Idle);
        let busy = RwSignal::new(false);
        let err = RwSignal::new(String::new());
        let ask = Layer::new().on_close(move || {
            stage.set(JoinStage::Idle);
            focus_soon(".ask .no");
        });
        let name = {
            let id = id.clone();
            Memo::new(move |was: Option<&String>| {
                home.info
                    .with(|s| s.cameras.iter().find(|c| c.id == id).map(|c| c.name.clone()))
                    .or_else(|| was.cloned())
                    .unwrap_or_default()
            })
        };
        Self {
            ctx,
            home,
            stage,
            busy,
            err,
            ask,
            name,
            id: StoredValue::new(id),
        }
    }

    /// Why it can't be answered now.
    pub(crate) fn blocked(self) -> Option<&'static str> {
        let Self { ctx, home, .. } = self;
        if ctx.is_read_only() {
            Some(w().tiles.this_account_cant_add_cameras)
        } else if home.fixed_from_here(ctx) {
            Some(w().tiles.add_at_home)
        } else {
            home.blocked(ctx).map(|lost| {
                if lost {
                    w().tiles.add_when_connected
                } else {
                    w().tiles.add_when_computer_back
                }
            })
        }
    }
}
