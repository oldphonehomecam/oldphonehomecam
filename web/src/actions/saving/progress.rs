//! How saving one choice goes.

/// How saving one field goes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum How {
    Saving,
    /// no answer in 15 s
    Slow,
    /// who gets it later
    Saved(Option<String>),
    /// the connection was lost meanwhile: the next list says
    Unknown,
    Failed(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ChoiceKind {
    Choice,
    /// asked first: what it deleted doesn't come back, so neither does an Undo
    Asked,
    Undo,
}

#[derive(Clone, PartialEq)]
pub(crate) struct ChoiceNote<C> {
    pub(crate) want: C,
    pub(crate) how: How,
    pub(crate) undo: Option<C>,
    pub(crate) kind: ChoiceKind,
}
