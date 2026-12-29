//! A code that links a home computer to this account: made when asked for, shown once.

use crate::actions::settings::home_change::home_url;
use crate::actions::settings::op::Op;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::{http, page};
use crate::locales::w;
use leptos::prelude::*;
use protocol::answers::ComputerToken;

/// A code that links a home computer to this account.
#[derive(Clone, Copy)]
pub(crate) struct ComputerCode {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    pub(crate) open: RwSignal<bool>,
    pub(crate) op: Op,
    pub(crate) token: RwSignal<Option<String>>,
    pub(crate) copied: RwSignal<bool>,
    /// before the code in use stops working
    pub(crate) asking: RwSignal<bool>,
    /// the home has a computer already
    pub(crate) has: Memo<bool>,
}

impl ComputerCode {
    pub(crate) fn new(ctx: Ctx, home: HomeCtx) -> Self {
        let (open, op) = (RwSignal::new(false), Op::new());
        let (token, copied) = (RwSignal::new(Option::<String>::None), RwSignal::new(false));
        let asking = RwSignal::new(false);
        let has = Memo::new(move |_| home.row(ctx).is_some_and(|m| m.has_computer));
        // shown once: closing the row forgets it
        Effect::new(move |_| {
            if !open.get() {
                token.set(None);
                copied.set(false);
                asking.set(false);
            }
        });
        Self {
            ctx,
            home,
            open,
            op,
            token,
            copied,
            asking,
            has,
        }
    }

    pub(crate) fn make(self) {
        let Self { op, token, .. } = self;
        self.asking.set(false);
        let url = home_url(self.home, "/token");
        op.run(
            w().settings.make_code_failed,
            async move { http::read::<ComputerToken>("POST", &url, None).await },
            move |made| {
                let origin = page::window().location().origin().unwrap_or_default();
                token.set(Some(format!(
                    "CLOUD_URL={origin}\nHOME_ID={}\nCOMPUTER_TOKEN={}",
                    made.id, made.computer_token
                )));
            },
        );
    }
}
