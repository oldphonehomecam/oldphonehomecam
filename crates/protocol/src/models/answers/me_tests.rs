//! Whom a browser talks to, and as whom.

use crate::models::answers::me::{Me, MyAccount, Usage};
use crate::models::answers::plan::{Plan, PlanLimits};

fn account(must_change_password: bool) -> Me {
    Me::Account(Box::new(MyAccount {
        account_id: "u-1".into(),
        email: "ana@example.org".into(),
        plan: Plan::Basic,
        limits: PlanLimits::default(),
        usage: Usage {
            storage_bytes: 1,
            egress_bytes: 2,
        },
        read_only_since: None,
        has_password: true,
        must_change_password,
        hour12: false,
    }))
}

#[test]
fn only_a_login_with_the_temporary_password_must_change_it() {
    assert!(account(true).must_change_password() && !account(true).logged_in());
    assert!(!account(false).must_change_password() && account(false).logged_in());
    let at_home = Me::AtHome {
        no_owner: true,
        setup: false,
        cloud_login: false,
        has_totp: false,
    };
    assert!(at_home.at_home() && !at_home.logged_in() && !at_home.must_change_password());
    assert!(!Me::LoggedOut.at_home() && !Me::LoggedOut.logged_in());
}

#[test]
fn it_comes_back_as_it_was_sent() {
    for me in [
        account(false),
        Me::LoggedOut,
        Me::AtHome {
            no_owner: false,
            setup: true,
            cloud_login: false,
            has_totp: false,
        },
    ] {
        let text = serde_json::to_string(&me).unwrap();
        assert_eq!(serde_json::from_str::<Me>(&text).unwrap(), me, "{text}");
    }
}
