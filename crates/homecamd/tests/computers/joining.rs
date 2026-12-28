//! A second computer joins the home, and gets a copy of all it has.

use protocol::{Action, ComputerAct};

use crate::computer::Computer;
use crate::phone::Phone;
use crate::socket::Ws;
use crate::{soon, DAY};

/// joining: nothing until the owner compares the code
pub async fn the_owner_lets_it_in(main: &Computer, spare: &mut Computer, first: &str) {
    // it was something else before: that must not come along
    spare.store().set("retention", r#"{"home_days":1}"#).unwrap();
    spare.store().set("owner", "another password").unwrap();
    spare.start(Some(main.https));
    soon("the spare shows a code", async || {
        spare.status().await["joining"]["code"].is_string()
    })
    .await;
    let code = spare.status().await["joining"]["code"].as_str().unwrap().to_string();
    let asks = main
        .health()
        .await
        .computers
        .into_iter()
        .find(|c| c.code.is_some())
        .expect("it asks");
    assert_eq!(
        (asks.code.as_deref(), code.len()),
        (Some(code.as_str()), 4),
        "both show the same"
    );
    assert!(
        !spare.in_charge().await && !spare.store().has(first).unwrap(),
        "nothing before that"
    );
    assert!(spare.ws().await.is_none(), "and no camera gets in there");
    let approve = |id: &str| Action::Computer {
        home_id: "home".into(),
        computer: id.into(),
        what: ComputerAct::Approve,
    };
    main.owner().await.act(approve(&asks.id)).await.unwrap();
}

/// the copy, and what comes next
pub async fn it_gets_a_copy(main: &Computer, spare: &Computer, phone: &Phone, camera: &mut Ws, first: &str) -> String {
    soon("the spare has the recordings", async || {
        spare.store().has(first).unwrap()
    })
    .await;
    let second = phone.records(camera, DAY + 60_000).await;
    soon("and the new ones", async || spare.store().has(&second).unwrap()).await;
    let st = spare.store();
    assert_eq!(st.get("home_name").unwrap().as_deref(), Some("Home"));
    assert_eq!(
        (st.get("retention").unwrap(), main.store().get("retention").unwrap()),
        (None, None),
        "none of its old settings"
    );
    assert!(st.get(&format!("camera_ok:{}", phone.key.id)).unwrap().is_some());
    assert_eq!(st.recordings("home", &phone.key.id, 0, i64::MAX).unwrap().len(), 3);
    soon("the main one knows it has all", async || {
        main.health().await.computers.iter().all(|c| c.behind == 0)
    })
    .await;
    let both = main.health().await.computers;
    assert_eq!(
        both.iter()
            .map(|c| (c.main, c.in_charge, c.online, c.behind))
            .collect::<Vec<_>>(),
        [(true, true, true, 0), (false, false, true, 0)]
    );
    soon(
        "the main one knows the spare's certificate, for the cameras",
        async || {
            let rows = main.store().get_prefix("computer:").unwrap();
            rows.len() == 2
                && rows.iter().all(|(_, c)| {
                    serde_json::from_str::<serde_json::Value>(c).unwrap()["certificate"]
                        .as_str()
                        .is_some_and(|h| h.len() == 64)
                })
        },
    )
    .await;
    soon("when the camera was last there", async || {
        spare.store().cameras("home").unwrap()[0].seen > 0
    })
    .await;
    // a browser that opens the spare's page is sent to the one in charge
    let (code, page) = spare.get("/watch?home_id=home").await;
    assert_eq!(
        (
            code,
            page.contains(&format!("location: http://127.0.0.1:{}/watch?home_id=home", main.http))
        ),
        (307, true),
        "{page}"
    );
    assert_eq!(spare.get("/api/me").await.0, 421);
    assert_eq!(
        spare.get("/api/discover").await.0,
        405,
        "phones may ask it which home it is"
    );
    second
}
