//! A camera that asks to join.

/// How a camera that asks to join stands with the owner.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum JoinStage {
    Idle,
    Adding,
    /// "Not mine": asks once, since it takes going to that device to undo it
    Refusing,
}
