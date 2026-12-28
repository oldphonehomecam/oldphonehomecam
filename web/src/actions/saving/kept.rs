//! Whether the settings read afterwards have what was sent.

use crate::actions::frame::{Banner, Tone};
use crate::actions::saving::change::{Change, Store};
use crate::actions::wording::lists::and;
use crate::adapters::{clock, page};
use crate::locales::{fill, w};
use leptos::prelude::*;

pub(crate) fn not_kept(store: &impl Store) -> String {
    if store.at_home() {
        w().settings.save_home_rejected
    } else {
        w().settings.this_wasnt_kept_try_again
    }
    .into()
}

/// After a yes: what the list read from now on doesn't have; none if no list came. A home computer's
/// list goes through the server and may be a moment behind.
pub(crate) async fn still_missing<S: Store>(store: &S, of: &[S::C]) -> Option<Vec<S::C>> {
    let mut left = None;
    for i in 0..8 {
        clock::sleep(i * 300).await;
        if store.again().await
            && let Some(v) = untrack(|| store.read())
        {
            let now: Vec<S::C> = of.iter().filter(|c| c.now(&v) != **c).cloned().collect();
            let done = now.is_empty();
            left = Some(now);
            if done {
                break;
            }
        }
    }
    left
}

/// Not saved, and its page is gone: whichever page shows says so.
pub(crate) fn lost<S: Store>(store: &S, of: &[S::C], maybe: bool) {
    let ctx = store.ctx();
    let (whose, url) = untrack(|| store.whose());
    let fields: Vec<String> = of.iter().map(|c| c.field().1.to_string()).collect();
    let what = fill(
        w().settings.changed_fields,
        &[("whose", &whose), ("fields", &and(&fields))],
    );
    let text = if maybe {
        fill(w().settings.it_isnt_known_if_this, &[("what", &what)])
    } else {
        fill(w().settings.this_wasnt_saved, &[("what", &what)])
    };
    ctx.frame.say(text.clone(), true);
    let mut b = Banner::new(Tone::Info, text, "");
    let shut = move || ctx.frame.banner.set(None);
    b.actions.push((
        w().settings.open,
        Callback::new(move |()| {
            shut();
            let _ = page::window().location().assign(&url);
        }),
    ));
    b.actions.push((w().shared.ok, Callback::new(move |()| shut())));
    ctx.frame.banner.set(Some(b));
}
