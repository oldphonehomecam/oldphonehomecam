//! Tells the Android app which page this is.

use crate::adapters::android::android_route_changed;
use leptos::prelude::*;
use leptos_router::hooks::use_location;

/// Tells the Android app which page this is.
#[component]
pub(crate) fn RouteSync() -> impl IntoView {
    let loc = use_location();
    Effect::new(move |_| {
        let path = loc.pathname.get();
        android_route_changed(&path);
    });
}
