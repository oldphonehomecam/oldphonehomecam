//! A home with several computers (docs/design/09-settings.md, Home computers): one that asks to
//! join, by the code both show, and the ones it has. With one computer none of this shows.

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::{Action, ComputerAct, ComputerHealth};

use super::health::ago_or_never;
use super::prefs::Fold;
use super::time::gb;
use super::{Ctx, Dot, HomeCtx, reason};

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
        let Some(c) = self.ctx.client.get_untracked() else { return self.err.set("⚠ Not connected. Try again in a moment.".into()) };
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.err.set(String::new());
        let site = self.home.site.with_untracked(|s| s.id.clone());
        spawn_local(async move {
            match c.act(Action::Computer { site, computer: id, what }).await {
                Ok(()) => {
                    self.ctx.frame.say(done, false);
                    // its report says the new state a moment later
                    crate::util::sleep(700).await;
                    self.home.load_health(self.ctx);
                }
                Err(e) => {
                    self.err.try_set(format!("⚠ That didn't work: {}.", reason(&e)));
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
                                <p class="l1">{format!("{} wants to join as another home computer.", name.get_value())}</p>
                                " "
                                <p class="l2">"Let it in only if it shows the code " <strong class="code">{code}</strong> "."</p>
                                {say.error()}
                            </div>
                            <div class="actions">
                                <button type="button" class="secondary" disabled=say.busy on:click=move |_| say.act(id.get_value(), ComputerAct::Approve, format!("{} is one of the home's computers now.", name.get_value()))>"Let it in"</button>
                                <button type="button" class="quiet" disabled=say.busy on:click=move |_| say.act(id.get_value(), ComputerAct::Remove, "Turned away.".into())>"No"</button>
                            </div>
                        </div>
                    }
                }
            </For>
        </Show>
    }
}

/// How one is, in a line.
fn line(ctx: Ctx, c: &ComputerHealth, tz: &str) -> (Dot, String) {
    let what = match (c.main, c.in_charge) {
        (true, true) => "Main computer",
        (true, false) => "Main computer, not in charge now",
        (false, true) => "In charge while the main one is away",
        (false, false) => "Spare",
    };
    if !c.online {
        return (Dot::Danger, format!("{what} · Offline · {}", ago_or_never(ctx, c.seen, tz)));
    }
    let copy = match (c.in_charge, c.behind) {
        (true, _) => String::new(),
        (false, 0) => " · copy up to date".into(),
        (false, n) => format!(" · copying, {n} to go"),
    };
    let space = if c.disk.total > 0 { format!(" · {} free", gb(c.disk.free)) } else { String::new() };
    (Dot::Ok, format!("{what}{copy}{space}"))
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
        let text = Signal::derive(move || this.with(|c| line(ctx, c, &home.tz()).1));
        let name = move || this.with(|c| c.name.clone());
        view! {
            <Fold title=Signal::derive(name) line=text open=open verb=if main { "About" } else { "Change" }>
                {if main {
                    view! { <p>"It does everything whenever it's on. To put another one in its place, choose “Make it the main computer” there."</p> }.into_any()
                } else {
                    view! {
                        <p>"It keeps a copy of everything, and takes over when the main computer is off."</p>
                        {say.error()}
                        <div class="actions">
                            <button type="button" class="secondary" disabled=say.busy on:click=move |_| say.act(id.get_value(), ComputerAct::Main, format!("{} is the main computer now.", name()))>"Make it the main computer"</button>
                            <button type="button" class="danger-secondary" disabled=say.busy on:click=move |_| say.act(id.get_value(), ComputerAct::Remove, format!("{} was taken out.", name()))>"Take it out"</button>
                        </div>
                        <p class="hint">"Taken out, it keeps the videos it has and can't open the home any more."</p>
                    }.into_any()
                }}
            </Fold>
        }
    };
    view! {
        <Show when=move || ids.with(|v| v.len() > 1)>
            <For each=move || ids.get() key=Clone::clone let:c>{row(c)}</For>
        </Show>
    }
}
