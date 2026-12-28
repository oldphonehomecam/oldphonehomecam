//! The question before unsaved changes are lost.

use crate::actions::frame::Frame;
use crate::adapters::page;
use crate::locales::w;
use leptos::prelude::*;

#[component]
pub(crate) fn UnsavedDialog(frame: Frame) -> impl IntoView {
    let stay = move || {
        frame.pending_leave.set(None);
    };
    let leave = move |_| {
        if let Some(cb) = frame.pending_leave.get_untracked() {
            frame.dirty_count.set(0);
            frame.pending_leave.set(None);
            cb.run(());
        }
    };
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape" {
            e.prevent_default();
            stay();
        }
    };
    Effect::new(move |_| {
        if frame.pending_leave.with(Option::is_some) {
            page::focus_soon("#unsaved-stay");
        }
    });
    view! {
        <Show when=move || frame.pending_leave.with(Option::is_some)>
            <div class="modal-backdrop" on:click=move |_| stay() on:keydown=keys>
                <div class="modal" role="alertdialog" aria-modal="true" aria-labelledby="unsaved-title" on:click=|e| e.stop_propagation()>
                    <h2 id="unsaved-title">{w().page.unsaved_changes}</h2>
                    <p>{w().page.your_changes_in_video_kept}</p>
                    <div class="actions">
                        <button type="button" id="unsaved-stay" on:click=move |_| stay()>{w().page.stay}</button>
                        <button type="button" class="danger-secondary" on:click=leave>{w().page.leave_without_saving}</button>
                    </div>
                </div>
            </div>
        </Show>
    }
}
