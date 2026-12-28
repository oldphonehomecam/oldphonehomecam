//! Who is in charge of the home.

use std::time::Duration;

use domain::Ms;

use crate::models::computers::{Beat, Standing};

/// How many pieces one in charge may still lack of this one, and this one still count as caught up.
pub const CAUGHT_UP: u64 = 20;

/// A computer's place in line: the main one first, then by when they joined.
pub fn rank(main: &str, id: &str, joined: Ms) -> (bool, Ms, String) {
    (id != main, joined, id.to_string())
}

/// Has this computer what it needs to be in charge? It is in charge already; or nobody is alive to
/// get anything from and it has `waited`; or every one alive sent all its settings (`synced`, with
/// its last beat) and, if in charge, lacks at most [`CAUGHT_UP`] pieces of it.
pub(crate) fn ready(in_charge: bool, waited: bool, alive: &[(bool, &Beat)]) -> bool {
    in_charge
        || if alive.is_empty() {
            waited
        } else {
            alive
                .iter()
                .all(|(synced, b)| *synced && (!b.charge || b.behind <= CAUGHT_UP))
        }
}

/// Is `me` in charge, with these others alive? The best one that is ready is. When a better one is
/// here but not ready, and nobody is in charge, it gets `patience` to become so (both just started).
pub fn leads(me: &Standing, others: &[Standing], vacant: Duration, patience: Duration) -> bool {
    let better = || others.iter().filter(|o| o.rank < me.rank);
    if !me.ready || better().any(|o| o.ready) {
        return false;
    }
    me.charge || better().next().is_none() || (!others.iter().any(|o| o.charge) && vacant >= patience)
}
