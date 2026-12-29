//! What is rarely needed in Settings, folded away: each home's name, computer and deletion, the data,
//! the account's end.

use crate::actions::connection::start_stop::Connection;
use crate::actions::state::home_ctx::HomeCtx;
use crate::components::fold::Fold;
use crate::locales::w;
use crate::pages::settings::computer_row::ComputerRow;
use crate::pages::settings::data_rows::DataRows;
use crate::pages::settings::delete_home::DeleteRow;
use crate::pages::settings::home_rows::NameRow;
use leptos::prelude::*;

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
                    <Fold id="set-rarely" title=Signal::stored(w().settings_page.rarely_needed.to_string()) line=Signal::stored(w().settings_page.rarely_needed_line.to_string()) open=open>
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
