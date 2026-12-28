//! Parts every page of the homes shares: its header, and words.

use crate::locales::{fill, w};

use domain::Ms;
use leptos::prelude::*;
use leptos_router::components::A;

use super::time::{hm, midnight, short_day};
use super::{Ctx, focus_soon, icon};
use crate::util;

/// A page's header: the way back (or the app's sign, up to the top), its title, and one control.
#[component]
pub(super) fn Header(
    /// where Back leads, in words, and what it does; none: this is the first page
    #[prop(optional)]
    back: Option<(Signal<String>, Callback<()>)>,
    #[prop(into)] title: Signal<String>,
    /// the title's id: focus goes there
    id: &'static str,
    /// under the title (which home)
    #[prop(optional, into)]
    under: Option<Signal<String>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let top = move |e: leptos::ev::MouseEvent| {
        e.prevent_default();
        util::window().scroll_to_with_x_and_y(0.0, 0.0);
    };
    let is_first = back.is_none();
    view! {
        <header class="bar">
            {match back {
                Some((to, go)) => view! {
                    <button class="bare back" aria-label=move || fill(w().shared.parts_back_to, &[("value", &to.get())]) title=move || to.get() on:click=move |_| go.run(())>{icon::back()}</button>
                }.into_any(),
                None => view! { <a class="mark" href="/watch" aria-label=w().shared.parts_old_phone_home_camera_to on:click=top><img src="/icons/icon.svg" alt="" width="28" height="28" /></a> }.into_any(),
            }}
            <h1 id=id tabindex="-1" class:first=is_first>
                <span translate="no">{title}</span>
                {under.map(|u| view! { <Show when=move || !u.with(String::is_empty)><small translate="no">{u}</small></Show> })}
            </h1>
            <div class="end">{children.map(|c| c())}</div>
        </header>
    }
}

/// The first page's control: the owner's Settings, or at home the way to log in. The Android app has
/// its own tab for a cloud home's settings.
#[component]
pub(super) fn HomeControl() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let click = move |_| {
        if let Some(f) = ctx.frame.owner_click.get_untracked() {
            f.run(());
        }
    };
    move || {
        if ctx.owner.get() {
            (!util::in_app() || ctx.lan.get())
                .then(|| view! { <A href=util::settings_url() attr:class="gear" attr:aria-label=w().settings.title attr:title=w().settings.title>{icon::settings()}</A> }.into_any())
        } else {
            ctx.lan.get().then(|| view! { <button id="owner-btn" class="quiet" aria-haspopup="dialog" on:click=click>{w().page.owner_log_in}</button> }.into_any())
        }
    }
}

/// "10:24", "Fri 25 Dec, 12:23": since when, in the home's time zone.
pub(super) fn since(ms: Ms, tz: &str) -> String {
    let today = midnight(util::now_ms(), tz);
    if ms >= today { hm(ms, tz) } else { fill(w().dates.date_at_time, &[("date", &short_day(ms, tz)), ("time", &hm(ms, tz))]) }
}

/// "a", "a and b", "a, b and c"
pub(super) fn and(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => fill(w().shared.list_and, &[("first", &rest.join(w().shared.list_separator)), ("and", &w().shared.and_), ("last", last)]),
    }
}

/// "Tuesday 22 December": a day's title; "Today", "Yesterday".
pub(super) fn day_title(day: Ms, tz: &str, now: Ms) -> String {
    super::time::day_title(day, tz, now, false)
}

/// A question in place of what it's about, before something that can't be undone: what goes, "Keep it"
/// (focused) and the act.
#[component]
pub(super) fn Ask(
    #[prop(into)] question: Signal<String>,
    #[prop(into)] keep: String,
    #[prop(into)] act: String,
    #[prop(into)] acting: String,
    busy: Signal<bool>,
    #[prop(into)] error: Signal<String>,
    #[prop(optional, into)] off: Signal<bool>,
    on_keep: Callback<()>,
    on_act: Callback<()>,
) -> impl IntoView {
    focus_soon(".askbox .keep");
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape" {
            e.prevent_default();
            e.stop_propagation();
            on_keep.run(());
        }
    };
    view! {
        <div class="askbox" role="group" aria-label=move || question.get() on:keydown=keys>
            <p>{question}</p>
            <Show when=move || !error.with(String::is_empty)><p class="field-error" role="alert">{error}</p></Show>
            <div class="actions">
                <button type="button" class="secondary keep" disabled=busy on:click=move |_| on_keep.run(())>{keep}</button>
                <button type="button" class="danger" disabled=move || busy.get() || off.get() aria-busy=move || busy.get().to_string() on:click=move |_| on_act.run(())>
                    {move || if busy.get() { acting.clone() } else { act.clone() }}
                </button>
            </div>
        </div>
    }
}
