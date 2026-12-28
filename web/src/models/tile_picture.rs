//! A card's picture.

use domain::Ms;

/// A card's picture: the newest of the last day.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Pic {
    Loading,
    /// its object URL and when it was taken
    Shown(String, Ms),
    /// none in the last day
    Empty,
    /// transient network/decode failure
    Failed,
    /// monthly viewing allowance reached
    Quota,
}
