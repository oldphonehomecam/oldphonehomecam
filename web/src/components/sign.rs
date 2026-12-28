//! The icon for how something is.

use crate::components::icon;
use leptos::prelude::*;

pub(crate) fn sign(kind: &str) -> AnyView {
    match kind {
        "bad" => icon::offline().into_any(),
        "todo" => icon::todo().into_any(),
        "ok" => icon::fine().into_any(),
        _ => icon::unknown().into_any(),
    }
}
