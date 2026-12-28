//! The owner's login with a home computer, kept by this browser.

use crate::adapters::storage;
use crate::adapters::store::client::Client;
use protocol::Action;

/// Is this connection the owner's? Through the server, its login; on the home computer's page, the owner
/// login this browser kept (forgotten once it no longer works: then the second answer is
/// true, the login has ended).
pub(crate) async fn is_owner(c: &Client) -> (bool, bool) {
    if matches!(&*c.welcome.borrow(), Some(protocol::Msg::Welcome { owner: true, .. })) {
        return (true, false);
    }
    if !c.is_lan() {
        return (false, false);
    }
    let Some(token) = storage::local_get(&lan_login_key(c)).filter(|t| !t.is_empty()) else {
        return (false, false);
    };
    let ok = c.act(Action::Resume { token }).await.is_ok();
    if !ok {
        storage::local_set(&lan_login_key(c), "");
    }
    (ok, !ok)
}

/// Where this browser keeps its owner login with a home computer.
pub(crate) fn lan_login_key(c: &Client) -> String {
    format!("hc_owner:{}", c.home_id())
}
