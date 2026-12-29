//! Which computer is the main one: a short restart doesn't change it, and the owner can.

use protocol::{Action, ComputerAct};

use crate::computer::Computer;
use crate::phone::Phone;
use crate::socket::Ws;
use crate::soon;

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
