//! Connects to whoever serves this page, or to another computer of the home.

use crate::adapters::link::Link;
use crate::adapters::me::me;
use crate::adapters::other_computers::others;
use crate::adapters::store::client::Client;
use crate::adapters::{cache, http, page};
use crate::models::account_info::AccountInfo;
use crate::services::account_answers::must_change;
use std::rc::Rc;

/// This page at another of the home's computers.
pub(crate) fn go_to(url: &str) {
    let l = page::window().location();
    let rest = format!(
        "{}{}{}",
        l.pathname().unwrap_or_default(),
        l.search().unwrap_or_default(),
        l.hash().unwrap_or_default()
    );
    let _ = l.replace(&format!("{}{rest}", url.trim_end_matches('/')));
}

/// The computer behind this page is off: does another one of the home answer? Then there.
pub(crate) async fn try_others() {
    for u in others() {
        if http::reachable(&u).await {
            return go_to(&u);
        }
    }
}

/// Connected: whom to, and what `/api/me` said of this browser.
pub(crate) struct Connected {
    pub(crate) client: Rc<Client>,
    pub(crate) lan: bool,
    pub(crate) account: AccountInfo,
    /// the home has no owner password
    pub(crate) no_owner: bool,
}

pub(crate) enum ConnectErr {
    NeedLogin,
    FreePlan(AccountInfo),
    Other { lan: Option<bool>, msg: String },
}

/// Connect to whoever serves this page. `/api/me` says first whether this browser may watch: a
/// Cloud `free` plan gets its own page without ever opening `/ws/view`. One that watched before
/// (`known`) most likely still may: it opens both at once.
pub(crate) async fn connect(known: bool) -> Result<Connected, ConnectErr> {
    let open = async || {
        let (link, inc) = Link::server().await?;
        Client::start(link, inc, "").await
    };
    let (me, early) = if known {
        let (me, c) = futures::future::join(me(), open()).await;
        (me, Some(c))
    } else {
        (me().await, None)
    };
    let me = me.map_err(|msg| {
        // another computer of the home is in charge: its page says where
        if let Some(there) = serde_json::from_str::<serde_json::Value>(&msg)
            .ok()
            .and_then(|v| v["moved"].as_str().map(String::from))
        {
            go_to(&there);
        }
        ConnectErr::Other { lan: None, msg }
    })?;
    let lan = me["lan"].as_bool().unwrap_or(false);
    let authed = me["owner"].as_bool().unwrap_or(false) || me["authenticated"].as_bool().unwrap_or(false);
    let account = AccountInfo::from_me(&me);
    let refused = if !lan && (!authed || must_change(&me)) {
        Some(ConnectErr::NeedLogin)
    } else if !lan && (account.plan == "free" || !account.watch_enabled) {
        Some(ConnectErr::FreePlan(account.clone()))
    } else {
        None
    };
    if let Some(e) = refused {
        if let Some(Ok(c)) = early {
            c.close();
        }
        return Err(e);
    }
    // somebody else's homes were kept here
    if cache::get::<serde_json::Value>("me").is_some_and(|(_, was)| was["account_id"] != me["account_id"]) {
        cache::clear();
    }
    cache::put("me", &me);
    let client = match early {
        Some(c) => c,
        None => open().await,
    };
    let client = client.map_err(|msg| ConnectErr::Other { lan: Some(lan), msg })?;
    Ok(Connected {
        client,
        lan,
        account,
        no_owner: lan && me["no_owner"].as_bool() == Some(true),
    })
}
