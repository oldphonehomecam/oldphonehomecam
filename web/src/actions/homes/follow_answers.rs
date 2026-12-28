//! What to say when nobody answers, on the start page and on the camera's.

use crate::actions::frame::{Banner, Frame, Tone};
use crate::actions::homes::use_home::Homes;
use crate::adapters::me::{forget_me, me};
use crate::adapters::other_computers::others;
use crate::adapters::{clock, storage};
use crate::locales::w;
use leptos::prelude::*;

/// Kept once a home's own computer answered at this address.
pub(crate) const AT_HOME: &str = "hc_at_home";

/// This address is a home computer's, by its last answer.
pub fn at_home() -> bool {
    storage::local_get(AT_HOME).as_deref() == Some("1") || !others().is_empty()
}

/// Does whoever serves this page answer? While nobody does: true, the strip says so and what to do
/// (not while `hush`), and it is asked again until somebody does.
pub fn follow_answers(homes: Homes, hush: Signal<bool>) -> RwSignal<bool> {
    let frame = expect_context::<Frame>();
    let down = RwSignal::new(false);
    let back = RwSignal::new(false);
    let Homes { searched, reload, .. } = homes;
    let again = Callback::new(move |()| {
        forget_me();
        reload.run(());
    });
    Effect::new(move |_| {
        if !searched.get() {
            return;
        }
        leptos::task::spawn_local(async move {
            let me = me().await;
            // the page was left meanwhile
            let Some(was) = down.try_get_untracked() else { return };
            if let Ok(me) = me {
                storage::local_set(AT_HOME, if me["lan"].as_bool() == Some(true) { "1" } else { "" });
                if was {
                    down.set(false);
                    back.set(true);
                    clock::sleep(3_000).await;
                    back.try_set(false);
                }
                return;
            }
            down.set(true);
            clock::sleep(5_000).await;
            if down.try_get_untracked() == Some(true) && searched.try_get_untracked() == Some(true) {
                again.run(());
            }
        });
    });
    Effect::new(move |_| {
        frame.banner.set(if hush.get() {
            None
        } else if down.get() {
            let mut b = if at_home() {
                Banner::new(
                    Tone::Danger,
                    w().start.the_home_computer_isnt_answering,
                    w().start.check_that_its_on_and,
                )
            } else {
                Banner::new(
                    Tone::Danger,
                    w().start.cant_connect_right_now,
                    w().start.check_your_internet,
                )
            };
            b.actions.push((w().start.try_now, again));
            Some(b)
        } else {
            back.get().then(|| Banner::new(Tone::Ok, w().start.connected_again, ""))
        });
    });
    on_cleanup(move || frame.banner.set(None));
    down
}
