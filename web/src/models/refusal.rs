//! A refusal from the server.

/// A refusal from the server: its status (0: no answer) and its words, for the console only. The
/// page says its own sentence for each.
pub(crate) struct Refusal {
    pub status: u16,
    pub body: String,
}

impl Refusal {
    /// The password's length is wrong ("the new password must have …").
    pub(crate) fn bad_length(&self) -> bool {
        self.status == 400 && self.body.trim().starts_with("the new password must have")
    }
}
