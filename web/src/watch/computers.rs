//! A home with several computers (docs/design/09-settings.md, Home computers): one that asks to
//! join, by the code both show, and the ones it has. With one computer none of this shows.

use crate::locales::{fill, rich, w};

use domain::ComputerHealth;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::{Action, ComputerAct};

use super::health::ago_or_never;
use super::settings::Fold;
use super::time::gb;
use super::{Ctx, HomeCtx, reason};

/// The owner's word on one: busy meanwhile, and what went wrong.
#[derive(Clone, Copy)]
struct Say {
    ctx: Ctx,
    home: HomeCtx,
    busy: RwSignal<bool>,
    err: RwSignal<String>,
}

impl Say {
    fn new(ctx: Ctx, home: HomeCtx) -> Self {
        Self { ctx, home, busy: RwSignal::new(false), err: RwSignal::new(String::new()) }
    }

    fn act(self, id: String, what: ComputerAct, done: String) {
        let Some(c) = self.ctx.client.get_untracked() else { return self.err.set(w().computers.not_connected_try_again_in.into()) };
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.err.set(String::new());
        let home_id = self.home.info.with_untracked(|s| s.id.clone());
        spawn_local(async move {
            match c.act(Action::Computer { home_id, computer: id, what }).await {
                Ok(()) => {
                    self.ctx.frame.say(done, false);
                    // its report says the new state a moment later
                    crate::util::sleep(700).await;
                    self.home.load_health(self.ctx);
                }
                Err(e) => {
                    self.err.try_set(fill(w().computers.that_didnt_work, &[("value", &reason(&e))]));
                }
            }
            self.busy.try_set(false);
        });
    }

    fn error(self) -> impl IntoView {
        view! { <span class="field-error block" role="alert">{self.err}</span> }
    }
}

fn list(home: HomeCtx) -> Memo<Vec<ComputerHealth>> {
    Memo::new(move |_| home.health.with(|h| h.as_ref().map_or_default(|h| h.computers.clone())))
}

/// Computers that ask to join, over the cameras: the owner compares the code.
#[component]
pub(super) fn ComputerAsks(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let all = list(home);
    let asks = Memo::new(move |_| all.with(|v| v.iter().filter_map(|c| Some((c.id.clone(), c.name.clone(), c.code.clone()?))).collect::<Vec<_>>()));
    let say = Say::new(ctx, home);
    view! {
        <Show when=move || ctx.owner.get() && !ctx.is_read_only()>
            <For each=move || asks.get() key=Clone::clone let((id, name, code))>
                {
                    let (id, name) = (StoredValue::new(id), StoredValue::new(name));
                    view! {
                        <div class="notice warn">
                            <div class="text">
                                <p class="l1">{fill(w().computers.wants_to_join_as_another, &[("name", &name.get_value())])}</p>
                                " "
                                <p class="l2">{rich(w().computers.compare_code, |key| (key == "code").then(|| view! { <strong class="code">{code.clone()}</strong> }.into_any()))}</p>
                                {say.error()}
                            </div>
                            <div class="actions">
                                <button type="button" class="secondary" disabled=say.busy on:click=move |_| say.act(id.get_value(), ComputerAct::Approve, fill(w().computers.is_one_of_the_homes, &[("name", &name.get_value())]))>{w().computers.let_it_in}</button>
                                <button type="button" class="quiet" disabled=say.busy on:click=move |_| say.act(id.get_value(), ComputerAct::Remove, w().computers.turned_away.into())>{w().computers.no}</button>
                            </div>
                        </div>
                    }
                }
            </For>
        </Show>
    }
}

/// How one is, in a line.
fn line(ctx: Ctx, c: &ComputerHealth, tz: &str) -> String {
    let what = match (c.main, c.in_charge) {
        (true, true) => w().computers.main_computer,
        (true, false) => w().computers.main_computer_not_in_charge,
        (false, true) => w().computers.in_charge_while_the_main,
        (false, false) => w().computers.spare,
    };
    if !c.online {
        return fill(w().computers.offline, &[("what", &what), ("value", &ago_or_never(ctx, c.seen, tz))]);
    }
    let copy = match (c.in_charge, c.behind) {
        (true, _) => String::new(),
        (false, 0) => w().computers.copy_up_to_date.into(),
        (false, n) => fill(w().computers.copying_to_go, &[("n", &n)]),
    };
    let space = if c.disk.total > 0 { fill(w().computers.free, &[("size", &gb(c.disk.free))]) } else { String::new() };
    fill(w().computers.status, &[("role", &what), ("copy", &copy), ("space", &space)])
}

/// In Settings: the home's computers, and the owner's choices about each.
#[component]
pub(super) fn ComputerRows(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let all = list(home);
    let ids = Memo::new(move |_| all.with(|v| v.iter().filter(|c| c.code.is_none()).map(|c| (c.id.clone(), c.main)).collect::<Vec<_>>()));
    let row = move |(id, main): (String, bool)| {
        let id = StoredValue::new(id);
        let this = Memo::new(move |was: Option<&ComputerHealth>| all.with(|v| v.iter().find(|c| id.with_value(|i| c.id == *i)).cloned()).or_else(|| was.cloned()).unwrap_or_default());
        let say = Say::new(ctx, home);
        let open = RwSignal::new(false);
        let text = Signal::derive(move || this.with(|c| line(ctx, c, &home.tz())));
        let name = move || this.with(|c| c.name.clone());
        view! {
            <li><Fold title=Signal::derive(name) line=text open=open>
                {if main {
                    view! { <p>{w().computers.it_does_everything_whenever_its}</p> }.into_any()
                } else {
                    view! {
                        <p>{w().computers.it_keeps_a_copy_of}</p>
                        {say.error()}
                        <div class="actions">
                            <button type="button" class="secondary" disabled=say.busy on:click=move |_| say.act(id.get_value(), ComputerAct::Main, fill(w().computers.is_the_main_computer_now, &[("name", &name())]))>{w().computers.make_it_the_main_computer}</button>
                            <button type="button" class="danger-secondary" disabled=say.busy on:click=move |_| say.act(id.get_value(), ComputerAct::Remove, fill(w().computers.was_taken_out, &[("name", &name())]))>{w().computers.take_it_out}</button>
                        </div>
                        <p class="hint">{w().computers.taken_out_it_keeps_the}</p>
                    }.into_any()
                }}
            </Fold></li>
        }
    };
    view! {
        <Show when=move || ids.with(|v| v.len() > 1)>
            <h2>{w().computers.home_computers}</h2>
            <ul class="set-list"><For each=move || ids.get() key=Clone::clone let:c>{row(c)}</For></ul>
        </Show>
    }
}
