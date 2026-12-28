//! What whoever serves this page says of this browser.

use crate::adapters::{clock, http};
use crate::models::res::Res;
use domain::Ms;
use futures::FutureExt;
use futures::future::{LocalBoxFuture, Shared};
use protocol::answers::Me;
use std::cell::RefCell;

/// `/api/me` answers for this long: the parts of a page that opens ask once between them
pub(crate) const ME_MS: Ms = 5_000;

type Asked = Shared<LocalBoxFuture<'static, Res<Me>>>;

thread_local! {
    static ME: RefCell<Option<(Ms, Asked)>> = const { RefCell::new(None) };
}

/// What whoever serves this page says of this browser (`/api/me`).
pub async fn me() -> Res<Me> {
    let now = clock::now_ms();
    let asked = ME.with_borrow_mut(|m| match m {
        Some((at, f)) if now - *at < ME_MS => f.clone(),
        _ => {
            let f = http::read("GET", "/api/me", None).boxed_local().shared();
            *m = Some((now, f.clone()));
            f
        }
    });
    let r = asked.await;
    if r.is_err() {
        forget_me();
    }
    r
}

/// Something changed (a login, a log-out, a new home): the next [`me`] asks again.
pub fn forget_me() {
    ME.set(None);
}

/// Is this page served by a home computer (on the LAN, without the server)?
pub async fn served_by_computer() -> bool {
    me().await.is_ok_and(|me| me.at_home())
}
