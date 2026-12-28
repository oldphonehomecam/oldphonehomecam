//! The question a page asks before what can't be undone.

use crate::actions::layer::Layer;
use crate::adapters::page::focus_soon;
use crate::components::ask::Ask;
use crate::locales::w;
use leptos::prelude::*;

#[derive(Clone)]
pub(crate) struct Asked {
    /// where it stands: its control's field
    pub(crate) at: u8,
    pub(crate) text: String,
    pub(crate) act: &'static str,
    pub(crate) acting: &'static str,
    pub(crate) yes: Callback<()>,
    /// focus goes back there
    pub(crate) from: String,
}

/// The question a page asks now, under its control. Back, Escape and "Keep it" are a no.
#[derive(Clone, Copy)]
pub(crate) struct Question {
    pub(crate) layer: Layer,
    pub(crate) asked: RwSignal<Option<Asked>>,
    pub busy: RwSignal<bool>,
    pub err: RwSignal<String>,
    /// what to do once it closed
    pub(crate) then: StoredValue<Option<Callback<()>>>,
}

impl Question {
    pub(crate) fn new() -> Self {
        let q = Self {
            layer: Layer::new(),
            asked: RwSignal::new(None),
            busy: RwSignal::new(false),
            err: RwSignal::new(String::new()),
            then: StoredValue::new(None),
        };
        let layer = q.layer.on_close(move || {
            let from = q.asked.try_update(Option::take).flatten().map(|a| a.from);
            q.busy.try_set(false);
            q.err.try_set(String::new());
            if let Some(f) = q.then.try_update_value(Option::take).flatten() {
                f.run(());
            } else if let Some(sel) = from {
                focus_soon(sel);
            }
        });
        Self { layer, ..q }
    }

    /// `act`: the yes, in a word or two, and while it's being done. `yes` ends with [`Self::close`].
    pub(crate) fn ask(
        self,
        at: u8,
        text: String,
        (act, acting): (&'static str, &'static str),
        from: String,
        yes: impl Fn() + Send + Sync + 'static,
    ) {
        let q = Asked {
            at,
            text,
            act,
            acting,
            yes: Callback::new(move |()| yes()),
            from,
        };
        self.err.set(String::new());
        self.asked.set(Some(q));
        self.layer.open();
    }

    pub(crate) fn close(self) {
        self.layer.close();
    }

    /// Close, and only then go on: what follows may go back in the history too.
    pub(crate) fn close_then(self, f: impl Fn() + Send + Sync + 'static) {
        if self.layer.is_open_now() {
            self.then.set_value(Some(Callback::new(move |()| f())));
            self.layer.close();
        } else {
            f();
        }
    }

    pub(crate) fn is_at(self, at: u8) -> bool {
        self.asked.with(|a| a.as_ref().is_some_and(|a| a.at == at))
    }

    /// The question, where it is asked.
    pub(crate) fn view(self, at: u8) -> impl IntoView {
        let here = Memo::new(move |_| self.is_at(at));
        move || {
            let a = here.get().then(|| self.asked.get_untracked()).flatten()?;
            Some(view! {
                <div class="set-ask">
                    <Ask question=a.text keep=w().shared.keep_it act=a.act acting=a.acting busy=self.busy.into() error=self.err on_keep=Callback::new(move |()| self.close()) on_act=a.yes />
                </div>
            })
        }
    }
}
