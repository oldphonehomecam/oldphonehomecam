//! A computer that isn't of this home yet asks to join: it waits while the owner decides, by the 4 digits
//! both show.

use protocol::computer::ComputerMsg;
use tokio::sync::watch;

use crate::actions::state::computers::Pending;
use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::computers::wire::{Wire, HELLO};

/// The name it is shown and kept by: its own, trimmed and at most 60 letters, or "Computer".
pub(crate) fn shown_name(name: &str) -> String {
    if name.trim().is_empty() {
        "Computer".into()
    } else {
        name.trim().chars().take(60).collect()
    }
}

/// Asks the owner whether the computer `id` may join, showing `code`; it hears it's still waiting all the
/// while. The owner's answer, or None when it hung up.
pub(crate) async fn ask_owner(
    computer: &ThisComputer,
    w: &mut Wire,
    id: &str,
    name: &str,
    code: String,
) -> Option<bool> {
    let me = &computer.computers;
    w.say(&ComputerMsg::Waiting);
    let (yes, mut answer) = watch::channel(None);
    me.pending.lock().expect("pending lock").insert(
        id.to_string(),
        Pending {
            name: name.to_string(),
            code,
            yes,
        },
    );
    computer.health_changed.notify_one();
    let mut still = tokio::time::interval(HELLO / 3);
    let said = loop {
        tokio::select! {
            r = answer.wait_for(Option::is_some) => break r.ok().and_then(|v| *v),
            // it hung up
            _ = w.hear.recv() => break None,
            _ = still.tick() => w.say(&ComputerMsg::Waiting),
        }
    };
    me.pending.lock().expect("pending lock").remove(id);
    computer.health_changed.notify_one();
    said
}
