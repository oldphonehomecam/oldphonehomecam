//! What is under the cameras in Settings: sharing, times and email, cloud usage, account, and rarely needed.

use crate::actions::connection::start_stop::Connection;
use crate::actions::state::home_ctx::HomeCtx;
use crate::components::computers::rows::ComputerRows;
use crate::locales::{rich, w};
use crate::pages::settings::account_rows::{AccountRows, LogOut};
use crate::pages::settings::clock_row::ClockRow;
use crate::pages::settings::family_row::FamilyRow;
use crate::pages::settings::home_rows::ZoneRow;
use crate::pages::settings::home_totp_row::HomeTotpRow;
use crate::pages::settings::language::LanguageRow;
use crate::pages::settings::rarely::Rarely;
use crate::pages::settings::recap_row::RecapRow;
use crate::pages::settings::space_rows::SpaceRows;
use leptos::prelude::*;
use protocol::answers::Plan;

/// What is under the cameras: sharing, times and emails, cloud usage, account, and rarely needed.
#[derive(Clone, Copy)]
pub(crate) struct SettingsLists {
    pub(crate) conn: Connection,
    pub(crate) homes: Memo<Vec<String>>,
    pub(crate) deleted: RwSignal<Option<String>>,
    pub(crate) cloud: Memo<bool>,
    pub(crate) several: Memo<bool>,
    pub(crate) no_homes: Memo<bool>,
}

impl SettingsLists {
    pub(crate) fn new(conn: Connection, homes: Memo<Vec<String>>, deleted: RwSignal<Option<String>>) -> Self {
        let ctx = conn.ctx;
        Self {
            conn,
            homes,
            deleted,
            cloud: Memo::new(move |_| !ctx.lan.get()),
            several: Memo::new(move |_| homes.with(|v| v.len() > 1)),
            no_homes: Memo::new(move |_| homes.with(Vec::is_empty)),
        }
    }

    /// A row of each home.
    pub(crate) fn each(
        self,
        f: fn(HomeCtx, bool) -> AnyView,
    ) -> impl Fn() -> Vec<AnyView> + Copy + Send + Sync + 'static {
        let (homes, several, ctx) = (self.homes, self.several, self.conn.ctx);
        move || {
            homes
                .get()
                .into_iter()
                .map(|id| f(HomeCtx::follow(ctx, id), several.get_untracked()))
                .collect_view()
        }
    }

    pub(crate) fn view(self) -> impl IntoView {
        let Self {
            conn,
            homes,
            deleted,
            cloud,
            several,
            no_homes,
        } = self;
        let ctx = conn.ctx;
        let has_family = Memo::new(move |_| {
            !ctx.lan.get()
                && ctx.account.with(|a| matches!(a.plan, Some(Plan::Basic | Plan::Plus)))
                && ctx.home_rows.with(|m| m.values().any(|h| !h.family))
        });
        let has_usage = Memo::new(move |_| {
            !ctx.lan.get()
                && ctx.account.with(|a| {
                    a.limits.storage_bytes > 0 || a.storage_used > 0 || a.limits.egress_bytes > 0 || a.egress_used > 0
                })
        });
        view! {
            <Show when=move || no_homes.get()>
                <section class="set-part"><h2>{w().shared.cameras}</h2><p class="hint">{rich(w().settings_page.empty_cameras, |k| (k == "add").then(|| view! { <a href="/watch">{w().settings_page.add_the_first_one}</a> }.into_any()))}</p></section>
            </Show>
            <Show when=move || cloud.get() fallback=move || view! {
                {self.each(|h, _| view! { <ComputerRows home=h /> }.into_any())}
                <section class="set-part set-global"><h2>{w().settings_page.security_and_preferences}</h2><ul class="set-list"><HomeTotpRow /><LanguageRow /><li><LogOut conn=conn /></li></ul></section>
            }>
                {self.each(|h, _| view! { <ComputerRows home=h /> }.into_any())}
                <Show when=move || has_family.get()>
                    <section class="set-part set-global"><h2>{w().settings_page.people_and_sharing}</h2><ul class="set-list">{self.each(|h, many| view! { <FamilyRow home=h several=many /> }.into_any())}</ul></section>
                </Show>
                <section class="set-part set-global">
                    <h2>{w().settings_page.times_and_email}</h2>
                    <ul class="set-list">{self.each(|h, many| view! { <RecapRow home=h several=many /> }.into_any())}<ClockRow />{self.each(|h, many| view! { <ZoneRow home=h several=many /> }.into_any())}<LanguageRow /></ul>
                </section>
                <Show when=move || has_usage.get()>
                    <section class="set-part set-global"><h2>{w().account.cloud_usage}</h2><ul class="set-list"><SpaceRows /></ul></section>
                </Show>
                <section class="set-part set-global"><h2>{w().settings_page.account}</h2><AccountRows conn=conn /></section>
                <Rarely homes=homes several=several conn=conn deleted=deleted />
            </Show>
        }
    }
}
