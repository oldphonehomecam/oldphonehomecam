//! What a choice that saves itself is: one field's new value, and where it is kept.

use crate::actions::homes::ctx::Ctx;
use crate::models::res::Res;

// ---- a choice that saves itself

/// One field's new value.
pub(crate) trait Change: Clone + PartialEq + Send + Sync + 'static {
    /// what the field is part of
    type Of: Clone + PartialEq + Default + Send + Sync + 'static;
    fn put(&self, v: &mut Self::Of);
    /// the same field as it is in `v`: what Undo puts back
    fn now(&self, v: &Self::Of) -> Self;
    /// the field, and what it's called in a sentence ("quality")
    fn field(&self) -> (u8, &'static str);
}

pub(crate) type Of<S> = <<S as Store>::C as Change>::Of;

/// Where settings are: as the newest list says, sent, and read again.
pub(crate) trait Store: Clone + Send + Sync + 'static {
    type C: Change;
    fn ctx(&self) -> Ctx;
    /// none: it isn't there any more
    fn read(&self) -> Option<Of<Self>>;
    async fn send(&self, v: Of<Self>) -> Res<()>;
    /// read again what [`Self::read`] tells; false if that failed
    async fn again(&self) -> bool {
        self.ctx().reload().await
    }
    /// whose settings: "Kitchen"; and the address where they are
    fn whose(&self) -> (String, String);
    /// a home computer keeps them (an old one drops what it doesn't know)
    fn at_home(&self) -> bool {
        false
    }
    /// who gets it only later, being offline
    fn later(&self, _c: &Self::C) -> Option<String> {
        None
    }
}
