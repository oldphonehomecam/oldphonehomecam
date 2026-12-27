//! Which place a cloud camera is in (docs/design/01-home.md, Several homes). A home is one Wi-Fi:
//! the server says when a camera just added comes from another one, and the owner is asked once.
//! Who has one home never reads the word.

use leptos::prelude::*;
use leptos::task::spawn_local;
use proto::Camera;

use super::prefs::Op;
use super::settings::{Fold, Gone};
use super::{Ctx, HomeCtx, PlaceAsk, focus_soon};
use crate::util;

/// Tell the server where a camera is: `to` a home by its id, or a new one by its name. `done`
/// gets that home's name; the list is read again.
fn say(ctx: Ctx, op: Op, home: HomeCtx, camera: String, to: Result<String, String>, done: impl FnOnce(String) + 'static) {
    let url = format!("/api/homes/{}/cameras/{camera}/place", home.site.with_untracked(|s| s.id.clone()));
    let body = match to {
        Ok(id) => serde_json::json!({ "home": id }),
        Err(name) => serde_json::json!({ "new": name, "tz": util::browser_tz() }),
    }
    .to_string();
    op.run("save it", async move { util::fetch_method("POST", &url, Some(&body)).await }, move |body| {
        let name = serde_json::from_str::<serde_json::Value>(&body).ok().and_then(|v| v["name"].as_str().map(String::from)).unwrap_or_default();
        // answered: the question goes at once
        ctx.home_meta.update(|m| m.values_mut().for_each(|h| h.place_asks.retain(|a| a.camera != camera)));
        done(name);
        ctx.refresh();
        // a moved camera connects again: online by then
        spawn_local(async move {
            util::sleep(4_000).await;
            ctx.refresh();
        });
    });
}

/// The name of a new place, typed.
#[component]
fn NewPlace(id: String, op: Op, on_name: Callback<String>, on_cancel: Callback<()>) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let field = StoredValue::new(id);
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        let n = name.get_untracked().trim().to_string();
        if n.is_empty() {
            op.err.set("⚠ Type a name for the place.".into());
            return focus_soon(format!("#{}", field.get_value()));
        }
        on_name.run(n);
    };
    focus_soon(format!("#{}", field.get_value()));
    view! {
        <form class="new-place" novalidate on:submit=submit>
            <div class="field">
                <label for=field.get_value()>"What do you call that place?"</label>
                <input id=field.get_value() type="text" maxlength="64" placeholder="Beach house" prop:value=move || name.get() on:input=move |e| name.set(event_target_value(&e)) />
            </div>
            <div class="actions">
                <button type="submit" disabled=op.busy aria-busy=move || op.busy.get().to_string()>{move || if op.busy.get() { "Saving…" } else { "Save" }}</button>
                <button type="button" class="quiet" disabled=op.busy on:click=move |_| on_cancel.run(())>"Cancel"</button>
            </div>
        </form>
    }
}

/// The question about one camera of `home`, until it's answered.
#[component]
pub(super) fn PlaceQuestion(home: HomeCtx, ask: PlaceAsk) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let op = Op::new();
    let naming = RwSignal::new(false);
    let PlaceAsk { camera, name, like } = ask;
    let id = StoredValue::new(camera);
    let cam = StoredValue::new(name);
    let answer = move |to: Result<String, String>| {
        let stays = to.as_ref().ok() == Some(&home.site.with_untracked(|s| s.id.clone()));
        say(ctx, op, home, id.get_value(), to, move |place| {
            let cam = cam.get_value();
            ctx.frame.say(if stays { format!("{cam} stays here.") } else { format!("{cam} is in {place} now.") }, false);
        });
    };
    let same = move |_| answer(Ok(home.site.with_untracked(|s| s.id.clone())));
    // another place this account already has, on that same Wi-Fi
    let known = like.and_then(|id| ctx.sites.with_untracked(|v| v.iter().find(|s| s.id == id).map(|s| (id, s.name.clone()))));
    let line = known.as_ref().map_or_else(|| "Is it in another place?".to_string(), |(_, n)| format!("It's on the same Wi-Fi as {n}. Is it there?"));
    let yes = StoredValue::new(known);
    view! {
        <div class="notice info place-ask" role="group" aria-label=format!("Where is {}?", cam.get_value())>
            <div class="text">
                <p class="l1">{format!("{} is on another Wi-Fi than your other cameras.", cam.get_value())}</p>
                " "
                <p class="l2">{line}</p>
            </div>
            {move || if naming.get() {
                view! { <NewPlace id=format!("place-{}", id.get_value()) op=op on_name=Callback::new(move |n| answer(Err(n))) on_cancel=Callback::new(move |()| { op.err.set(String::new()); naming.set(false); }) /> }.into_any()
            } else {
                view! {
                    <div class="actions">
                        <button type="button" class="secondary" disabled=op.busy on:click=same>"No, same place"</button>
                        <button type="button" class="secondary" disabled=op.busy on:click=move |_| match yes.get_value() {
                            Some((id, _)) => answer(Ok(id)),
                            None => naming.set(true),
                        }>{yes.with_value(|y| y.as_ref().map_or_else(|| "Yes, another place".to_string(), |(_, n)| format!("Yes, in {n}")))}</button>
                    </div>
                }.into_any()
            }}
            {op.error()}
        </div>
    }
}

/// The questions about a home's cameras; `only` one of them.
#[component]
pub(super) fn PlaceQuestions(home: HomeCtx, #[prop(optional, into)] only: Option<String>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let asks = Memo::new(move |_| {
        let mut v = home.meta(ctx).map_or_default(|m| m.place_asks);
        v.retain(|a| only.as_ref().is_none_or(|id| a.camera == *id));
        v
    });
    view! {
        <Show when=move || ctx.owner.get() && !ctx.is_read_only()>
            <For each=move || asks.get() key=|a| a.camera.clone() let:ask>
                <PlaceQuestion home=home ask=ask />
            </For>
        </Show>
    }
}

/// In a camera's settings, when there are several places: which one it is in. A home computer's
/// cameras are where that computer is.
#[component]
pub(super) fn PlaceSetting(home: HomeCtx, cam: Memo<Option<Camera>>, moved: Callback<Gone>, #[prop(into)] off: Signal<bool>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let op = Op::new();
    let naming = RwSignal::new(false);
    let select = NodeRef::<leptos::html::Select>::new();
    let cancel = Callback::new(move |()| {
        op.err.set(String::new());
        naming.set(false);
        if let Some(s) = select.get_untracked() {
            s.set_value(&home.site.with_untracked(|s| s.id.clone()));
            let _ = s.focus();
        }
    });
    let id = move || cam.with_untracked(|c| c.as_ref().map(|c| (c.id.clone(), c.name.clone())));
    let shown = Memo::new(move |_| {
        let one = cam.with(|c| c.as_ref().map(|c| c.id.clone()));
        ctx.sites.with(|v| v.len() > 1) && one.is_some_and(|id| home.meta(ctx).is_some_and(|m| m.movable.contains(&id)))
    });
    let go = move |to: Result<String, String>| {
        let Some((id, name)) = id() else { return };
        say(ctx, op, home, id, to, move |place| moved.run(Gone::Moved(name, place)));
    };
    let pick = move |e: leptos::ev::Event| {
        let to = event_target_value(&e);
        op.err.set(String::new());
        naming.set(to.is_empty());
        if !to.is_empty() && to != home.site.with_untracked(|s| s.id.clone()) {
            go(Ok(to));
        }
    };
    let options = move || {
        let here = home.site.with(|s| s.id.clone());
        ctx.sites.get().into_iter().map(|s| view! { <option value=s.id.clone() selected=s.id == here>{s.name}</option> }).collect_view()
    };
    let open = RwSignal::new(false);
    let line = Signal::derive(move || format!("In {}. Its videos move with it.", home.site.with(|s| s.name.clone())));
    view! {
        <Show when=move || shown.get()>
            <li>
                <Fold title=Signal::stored("Another place".to_string()) line=line open=open>
                    <div class="field">
                        <label for="cs-place">"This camera is in"</label>
                        <select id="cs-place" node_ref=select disabled=move || op.busy.get() || off.get() on:change=pick>
                            {options}
                            <option value="">"Another place…"</option>
                        </select>
                    </div>
                    <Show when=move || naming.get()>
                        <NewPlace id="cs-new-place".into() op=op on_name=Callback::new(move |n| go(Err(n))) on_cancel=cancel />
                    </Show>
                    {op.error()}
                </Fold>
            </li>
        </Show>
    }
}
