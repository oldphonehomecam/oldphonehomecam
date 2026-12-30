//! State and API operations for the home computer's optional 6-digit code (B4).

use crate::actions::connection::owner_login::lan_login_key;
use crate::actions::state::ctx::Ctx;
use crate::actions::wording::reasons::reason_sentence;
use crate::adapters::{clock, http, me, page::focus_soon, storage};
use crate::locales::w;
use crate::models::{failure::Failure, res::Res};
use leptos::{prelude::*, task::spawn_local};
use protocol::Reason;

#[derive(Clone, Copy)]
pub(crate) struct HomeTotp {
    pub(crate) ctx: Ctx,
    pub(crate) enabled: RwSignal<Option<bool>>,
    pub(crate) busy: RwSignal<bool>,
    pub(crate) secret: RwSignal<Option<String>>,
    pub(crate) confirm_off: RwSignal<bool>,
    pub(crate) need_login: RwSignal<bool>,
    pub(crate) err: RwSignal<Option<String>>,
    pub(crate) status: RwSignal<Option<&'static str>>,
}

impl HomeTotp {
    pub(crate) fn new(ctx: Ctx) -> Self {
        let (enabled, secret) = (RwSignal::new(None), RwSignal::new(None));
        let (busy, confirm_off, need_login) = (RwSignal::new(false), RwSignal::new(false), RwSignal::new(false));
        let (err, status) = (RwSignal::new(None), RwSignal::new(None));
        Self {
            ctx,
            enabled,
            busy,
            secret,
            confirm_off,
            need_login,
            err,
            status,
        }
    }

    fn run<F, Fut>(self, f: F)
    where
        F: FnOnce(String) -> Fut + 'static,
        Fut: Future<Output = Res<()>> + 'static,
    {
        let client = self.ctx.client.try_get_untracked().flatten();
        let tok = client
            .and_then(|c| storage::local_get(&lan_login_key(&c)))
            .unwrap_or_default();
        self.busy.set(true);
        self.err.set(None);
        self.need_login.set(false);
        spawn_local(async move {
            if let Err(e) = f(tok).await {
                let msg = if matches!(e, Failure::Refused(Reason::WrongCode { .. })) {
                    focus_soon("#home-totp-code");
                    w().settings_page.home_code_wrong.into()
                } else {
                    if matches!(e, Failure::Refused(Reason::LoginNeeded)) {
                        let _ = self.need_login.try_set(true);
                    }
                    format!("⚠ {}", reason_sentence(&e))
                };
                let _ = self.err.try_set(Some(msg));
            }
            let _ = self.busy.try_set(false);
        });
    }

    pub(crate) fn start(self) {
        self.run(move |tok| async move {
            let r: serde_json::Value = http::read_auth("POST", "/api/owner/totp/start", None, &tok).await?;
            let _ = self.secret.try_set(r["secret"].as_str().map(str::to_string));
            Ok(())
        });
    }

    pub(crate) fn set_enabled(self, digits: Option<String>) {
        self.run(move |tok| async move {
            let on = digits.is_some();
            if let Some(code) = digits {
                let body = Some(serde_json::json!({ "code": code }));
                http::ask_auth("POST", "/api/owner/totp/enable", body, Some(&tok)).await?;
                let _ = self.secret.try_set(None);
            } else {
                http::ask_auth("DELETE", "/api/owner/totp", None, Some(&tok)).await?;
                let _ = self.confirm_off.try_set(false);
                focus_soon("#home-totp-on-btn");
            }
            me::forget_me();
            let _ = self.enabled.try_set(Some(on));
            let s = &w().settings_page;
            let (msg, sr) = if on {
                (s.home_code_turned_on, s.home_code_turned_on_sr)
            } else {
                (s.home_code_turned_off, s.home_code_turned_off_sr)
            };
            let _ = self.status.try_set(Some(msg));
            self.ctx.frame.say(sr, false);
            spawn_local(async move {
                clock::sleep(4000).await;
                let _ = self.status.try_set(None);
            });
            Ok(())
        });
    }
}
