//! What homecam talks about, as docs/DICTIONARY.md names it, and the rules that need nothing else.

pub mod models;

pub use models::{
    camera::*, hash::*, health::*, home::*, kind::*, piece::*, recap::*, recording::*, retention::*, time::*, wifi::*,
};
