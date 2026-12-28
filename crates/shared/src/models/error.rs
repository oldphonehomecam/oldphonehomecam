//! What goes wrong, as most of the home's code passes it on.

pub type Error = Box<dyn std::error::Error + Send + Sync>;
