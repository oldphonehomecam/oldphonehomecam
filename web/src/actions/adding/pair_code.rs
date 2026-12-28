//! Asks the server for the code of an old phone.

use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::wording::reasons::reason;
use crate::adapters::interval::Interval;
use crate::adapters::page::visible;
use crate::adapters::{clock, http};
use crate::locales::w;
use crate::models::pair_code::{Code, QrPair};
use leptos::prelude::*;
use leptos::task::spawn_local;

pub(crate) fn now_secs() -> u64 {
    (clock::now_ms() / 1000).max(0) as u64
}

/// The code for an old phone, kept fresh while it's seen.
#[derive(Clone, Copy)]
pub(crate) struct PairCode {
    pub(crate) home: HomeCtx,
    pub(crate) code: RwSignal<Code>,
    pub(crate) asking: StoredValue<bool>,
}

impl PairCode {
    pub(crate) fn new(home: HomeCtx) -> Self {
        let p = Self {
            home,
            code: RwSignal::new(Code::Loading),
            asking: StoredValue::new(false),
        };
        p.ask();
        // a new one a little before the old one ends (which works until then), while somebody sees it
        let timer = Interval::new(5_000, move || {
            if visible()
                && p.code
                    .try_with_untracked(|c| matches!(c, Code::Ready(q) if now_secs() + 40 >= q.expires_at))
                    == Some(true)
            {
                p.ask();
            }
        });
        let timer = StoredValue::new_local(Some(timer));
        on_cleanup(move || timer.set_value(None));
        p
    }

    pub(crate) fn ask(self) {
        let Self { home, code, asking } = self;
        if asking.get_value() {
            return;
        }
        asking.set_value(true);
        let home_id = home.info.with_untracked(|s| s.id.clone());
        spawn_local(async move {
            let next = match http::fetch_method("POST", &format!("/api/homes/{home_id}/pair"), None).await {
                Ok((200, body)) => match serde_json::from_str::<QrPair>(&body) {
                    Ok(mut q) => {
                        if q.expires_at == 0 {
                            q.expires_at = now_secs().saturating_add(300);
                        }
                        Code::Ready(q)
                    }
                    Err(e) => Code::Failed(e.to_string()),
                },
                Ok((403, _)) => Code::Forbidden,
                Ok((_, why)) => Code::Failed(reason(why.trim())),
                Err(_) => Code::Failed(w().pair.no_answer.into()),
            };
            asking.try_set_value(false);
            // the one shown stays while it still works: the next try is seconds away
            code.try_update(|c| {
                if !matches!((&next, &*c), (Code::Failed(_), Code::Ready(q)) if q.expires_at > now_secs()) {
                    *c = next;
                }
            });
        });
    }
}
