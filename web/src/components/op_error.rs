//! What went wrong with a row's change.

use crate::actions::settings::op::Op;
use leptos::prelude::*;

impl Op {
    pub(crate) fn error(self) -> impl IntoView {
        view! { <span class="field-error block" role="alert">{self.err}</span> }
    }
}
