//! What is under the cameras in Settings: times and emails, the account, and what is rarely needed.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::connection::start_stop::Connection;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::components::computers::rows::ComputerRows;
use crate::components::fold::Fold;
use crate::locales::{rich, w};
use crate::pages::settings::account_rows::{AccountRows, LogOut};
use crate::pages::settings::clock_row::ClockRow;
use crate::pages::settings::computer_row::ComputerRow;
use crate::pages::settings::data_rows::DataRows;
use crate::pages::settings::home_rows::{DeleteRow, NameRow, ZoneRow};
use crate::pages::settings::language::LanguageRow;
use crate::pages::settings::recap_row::RecapRow;
use leptos::prelude::*;

/// What is under the cameras: the times and emails, the account, and what is rarely needed.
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
        let cloud = Memo::new(move |_| !ctx.lan.get());
        let several = Memo::new(move |_| homes.with(|v| v.len() > 1));
        let no_homes = Memo::new(move |_| homes.with(Vec::is_empty));
        Self {
            conn,
            homes,
            deleted,
            cloud,
            several,
            no_homes,
        }
    }

    /// A row of each home.
    pub(crate) fn each(
        self,
        f: fn(HomeCtx, bool) -> AnyView,
    ) -> impl Fn() -> Vec<AnyView> + Copy + Send + Sync + 'static {
        let Self { homes, several, .. } = self;
        let ctx = self.conn.ctx;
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
        view! {
            <Show when=move || no_homes.get()>
                <section class="set-part"><h2>{w().shared.cameras}</h2><p class="hint">{rich(w().settings_page.empty_cameras, |key| (key == "add").then(|| view! { <a href="/watch">{w().settings_page.add_the_first_one}</a> }.into_any()))}</p></section>
            </Show>
            <Show when=move || cloud.get() fallback=move || view! {
                <section class="set-part">
                    {self.each(|h, _| view! { <ComputerRows home=h /> }.into_any())}
                    <ul class="set-list"><LanguageRow /><li><LogOut conn=conn /></li></ul>
                </section>
            }>
                {self.each(|h, _| view! { <ComputerRows home=h /> }.into_any())}
                <section class="set-part">
                    <h2>{w().settings_page.times_and_email}</h2>
                    <ul class="set-list">
                        {self.each(|h, many| view! { <RecapRow home=h several=many /> }.into_any())}
                        <ClockRow />
                        {self.each(|h, many| view! { <ZoneRow home=h several=many /> }.into_any())}
                        <LanguageRow />
                    </ul>
                </section>
                <section class="set-part">
                    <h2>{w().settings_page.account}</h2>
                    <AccountRows conn=conn />
                </section>
                <Rarely homes=homes several=several conn=conn deleted=deleted />
            </Show>
        }
    }
}

/// What is rarely needed, folded: each home's name, computer and deletion, the data, the account's end.
#[component]
pub(crate) fn Rarely(
    homes: Memo<Vec<String>>,
    several: Memo<bool>,
    conn: Connection,
    deleted: RwSignal<Option<String>>,
) -> impl IntoView {
    let ctx = conn.ctx;
    let open = RwSignal::new(false);
    view! {
        <section class="set-part">
            <ul class="set-list">
                <li>
                    <Fold id="set-rarely" title=Signal::stored(w().settings_page.rarely_needed.to_string()) line=Signal::stored(w().settings_page.names_home_computer_your_data.to_string()) open=open>
                        <ul class="set-list">
                            {move || homes.get().into_iter().map(|id| {
                                let home = HomeCtx::follow(ctx, id);
                                let many = several.get_untracked();
                                view! {
                                    <NameRow home=home several=many />
                                    <ComputerRow home=home several=many />
                                    {many.then(|| view! { <DeleteRow home=home /> })}
                                }
                            }).collect_view()}
                            <DataRows conn=conn deleted=deleted />
                        </ul>
                    </Fold>
                </li>
            </ul>
        </section>
    }
}
