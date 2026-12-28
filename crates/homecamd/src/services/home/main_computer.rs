//! Who is in charge of the home.

use std::time::Duration;

use crate::models::computers::Standing;

/// Is `me` in charge, with these others alive? The best one that is ready is. When a better one is
/// here but not ready, and nobody is in charge, it gets `patience` to become so (both just started).
pub fn leads(me: &Standing, others: &[Standing], vacant: Duration, patience: Duration) -> bool {
    let better = || others.iter().filter(|o| o.rank < me.rank);
    if !me.ready || better().any(|o| o.ready) {
        return false;
    }
    me.charge || better().next().is_none() || (!others.iter().any(|o| o.charge) && vacant >= patience)
}
