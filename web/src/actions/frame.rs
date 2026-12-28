//! The page frame every screen shares.

use leptos::prelude::*;

/// How the top bar's owner control looks; the page that has one sets it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum OwnerCtl {
    #[default]
    None,
    /// "Owner log in", its panel open or not
    LogIn { open: bool },
    /// the owner's here: "Settings", where "Log out" is
    Owner,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Ok,
    Warn,
    Danger,
    /// a note with no dot (surface tone)
    Info,
}

/// The strip under the top bar: connection problems, and a few notes about the login.
#[derive(Clone)]
pub struct Banner {
    pub tone: Tone,
    pub text: String,
    pub more: String,
    /// quiet buttons at its end
    pub actions: Vec<(&'static str, Callback<()>)>,
}

impl Banner {
    pub fn new(tone: Tone, text: impl Into<String>, more: impl Into<String>) -> Self {
        Self {
            tone,
            text: text.into(),
            more: more.into(),
            actions: vec![],
        }
    }
}

/// The page frame every screen shares: the top bar's owner control, the banner slot, unsaved-draft
/// guard, embedded Android shell detection, and the screen reader's live regions.
#[derive(Clone, Copy)]
pub struct Frame {
    pub owner: RwSignal<OwnerCtl>,
    /// what the owner control does when clicked
    pub owner_click: RwSignal<Option<Callback<()>>>,
    /// true when signed into the cloud server (never set on LAN guest mode)
    pub cloud_signed_in: RwSignal<bool>,
    /// true when served by a home's LAN home computer
    pub lan: RwSignal<bool>,
    /// true when cloud inside the Android app's embedded `WebView`
    pub embedded: bool,
    /// number of active forms with unsaved edits (e.g. Video kept)
    pub dirty_count: RwSignal<u32>,
    /// pending navigation/action waiting on the "Unsaved changes" dialog
    pub pending_leave: RwSignal<Option<Callback<()>>>,
    pub banner: RwSignal<Option<Banner>>,
    pub(crate) polite: RwSignal<String>,
    pub(crate) assertive: RwSignal<String>,
}

impl Frame {
    pub(crate) fn new(embedded: bool) -> Self {
        Self {
            owner: RwSignal::new(OwnerCtl::None),
            owner_click: RwSignal::new(None),
            cloud_signed_in: RwSignal::new(false),
            lan: RwSignal::new(false),
            embedded,
            dirty_count: RwSignal::new(0),
            pending_leave: RwSignal::new(None),
            banner: RwSignal::new(None),
            polite: RwSignal::new(String::new()),
            assertive: RwSignal::new(String::new()),
        }
    }

    /// Tell a screen reader (politely, or at once for errors). Set afresh, so the same words
    /// twice are read twice.
    pub fn say(self, text: impl Into<String>, urgent: bool) {
        let region = if urgent { self.assertive } else { self.polite };
        let text = text.into();
        region.set(String::new());
        set_timeout(move || region.set(text), std::time::Duration::from_millis(50));
    }

    pub fn is_dirty(self) -> bool {
        self.dirty_count.get_untracked() > 0
    }

    /// Run `action` immediately if clean, or ask first in the Unsaved-Changes dialog.
    pub fn guard(self, action: impl Fn() + Send + Sync + 'static) {
        if self.is_dirty() {
            self.pending_leave.set(Some(Callback::new(move |()| action())));
        } else {
            action();
        }
    }
}
