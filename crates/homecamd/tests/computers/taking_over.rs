//! The spare takes over when the main one is gone, and gives it back.

use std::time::Duration;

use domain::{Camera, CameraSettings};
use futures_util::StreamExt;
use protocol::{Action, ComputerAct, Msg};
use tokio_tungstenite::tungstenite::Message;

use crate::computer::Computer;
use crate::phone::Phone;
use crate::socket::Ws;
use crate::{soon, DAY};

/// the main one stops: the spare takes over
pub async fn the_spare_takes_over(main: &mut Computer, spare: &Computer, phone: &Phone, camera: Ws) -> (String, Ws) {
    main.stop();
    drop(camera);
    soon("the spare is in charge", async || spare.in_charge().await).await;
    let (mut camera, m) = phone.connect(spare).await;
    assert!(
        matches!(m, Msg::Welcome { home_name, .. } if home_name == "Home"),
        "the phone needs no new approval"
    );
    let third = phone.records(&mut camera, DAY + 120_000).await;
    let mut owner = spare.owner().await;
    owner
        .act(Action::DeleteRecording {
            home_id: "home".into(),
            camera: phone.key.id.clone(),
            recording: format!("p{DAY}"),
        })
        .await
        .unwrap();
    owner
        .act(Action::SetCamera {
            camera: phone.key.id.clone(),
            name: "Front door".into(),
            settings: CameraSettings::default(),
        })
        .await
        .unwrap();
    let both = spare.health().await.computers;
    assert_eq!(
        both.iter().map(|c| (c.main, c.in_charge, c.online)).collect::<Vec<_>>(),
        [(true, false, false), (false, true, true)]
    );
    assert!(
        owner
            .act(Action::Computer {
                home_id: "home".into(),
                computer: both[0].id.clone(),
                what: ComputerAct::Remove
            })
            .await
            .is_err(),
        "the main one can't be taken out"
    );
    (third, camera)
}

/// the main one is back: it catches up, then takes over again
pub async fn the_main_one_is_back(
    main: &mut Computer,
    spare: &Computer,
    phone: &Phone,
    mut camera: Ws,
    first: &str,
    third: &str,
) -> Ws {
    main.start(None);
    soon("it is up", async || main.status().await.is_object()).await;
    assert!(!main.in_charge().await, "not before it has caught up");
    soon("the main one is in charge again", async || main.in_charge().await).await;
    assert!(main.store().has(third).unwrap(), "with what it missed");
    soon("the spare steps back", async || !spare.in_charge().await).await;
    let t = tokio::time::timeout(Duration::from_secs(3), async {
        while !matches!(camera.0.next().await, None | Some(Err(_) | Ok(Message::Close(_)))) {}
    })
    .await;
    assert!(t.is_ok(), "and lets its cameras go");
    let st = main.store();
    assert!(
        !st.has(first).unwrap(),
        "what the owner deleted meanwhile is gone here too"
    );
    assert_eq!(
        st.cameras("home")
            .unwrap()
            .iter()
            .map(|c: &Camera| c.name.as_str())
            .collect::<Vec<_>>(),
        ["Front door"]
    );
    let (camera, m) = phone.connect(main).await;
    assert!(matches!(m, Msg::Welcome { .. }));
    camera
}

/// a short stop (an update) changes nothing
pub async fn a_restart_changes_nothing(main: &mut Computer, spare: &Computer, camera: Ws) {
    main.stop();
    main.start(None);
    soon("back from a restart", async || main.in_charge().await).await;
    assert!(!spare.in_charge().await);
    drop(camera);
}

/// the owner makes the spare the main one
pub async fn the_owner_changes_the_main_one(main: &Computer, spare: &Computer, phone: &Phone) -> (String, Ws) {
    let id = main.health().await.computers[1].id.clone();
    main.owner()
        .await
        .act(Action::Computer {
            home_id: "home".into(),
            computer: id.clone(),
            what: ComputerAct::Main,
        })
        .await
        .unwrap();
    soon("the other one is the main now", async || {
        spare.in_charge().await && !main.in_charge().await
    })
    .await;
    let back = spare.health().await.computers.into_iter().find(|c| !c.main).unwrap().id;
    spare
        .owner()
        .await
        .act(Action::Computer {
            home_id: "home".into(),
            computer: back.clone(),
            what: ComputerAct::Main,
        })
        .await
        .unwrap();
    soon("and back", async || main.in_charge().await && !spare.in_charge().await).await;
    let (camera, _) = phone.connect(main).await;
    (id, camera)
}
