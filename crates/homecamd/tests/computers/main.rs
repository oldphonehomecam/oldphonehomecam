//! Two computers in one home, as real programs on their own ports: joining by the code, the copy,
//! taking over, giving back, and being taken out (docs/ARCHITECTURE.md, Several home computers).

mod computer;
mod elsewhere;
mod joining;
mod leaving;
mod main_one;
mod page;
mod phone;
mod socket;
mod taking_over;

use std::time::{Duration, Instant};

use computer::Computer;
use phone::Phone;
use protocol::{Action, Msg};
use shared::password;

/// The first of the recordings is at this time.
const DAY: i64 = 1_800_000_000_000;

async fn soon(what: &str, mut ok: impl AsyncFnMut() -> bool) {
    let t = Instant::now();
    while !ok().await {
        assert!(t.elapsed() < Duration::from_secs(12), "not in time: {what}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    eprintln!("-- {what}: {} ms", t.elapsed().as_millis());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_spare_computer_joins_takes_over_and_gives_back() {
    let (mut main, mut spare) = (Computer::new("main"), Computer::new("spare"));
    {
        let st = main.store();
        st.settings()
            .set("owner", &password::hash_password("a long password"))
            .unwrap();
        st.settings().set("home_name", "Home").unwrap();
    }
    main.start(None);
    soon("the only computer is in charge at once", async || {
        main.in_charge().await
    })
    .await;
    let phone = Phone::new(&main.dir);
    assert!(
        matches!(phone.connect(&main).await.1, Msg::Error { .. }),
        "waits for the owner"
    );
    main.owner()
        .await
        .act(Action::ApproveCamera {
            camera: phone.key.id.clone(),
        })
        .await
        .unwrap();
    let (mut camera, m) = phone.connect(&main).await;
    assert!(matches!(m, Msg::Welcome { .. }));
    let first = phone.records(&mut camera, DAY).await;
    assert_eq!(main.health().await.computers, [], "nothing about computers with one");

    // one whose file is gone must not hold up the others
    let lost = phone.records(&mut camera, DAY - 60_000).await;
    {
        let st = main.store();
        let p = st.pieces().get(&lost).unwrap().unwrap();
        std::fs::remove_file(
            main.dir
                .join("home")
                .join(&p.camera)
                .join(p.day_path())
                .join(p.file_name()),
        )
        .unwrap();
    }

    joining::the_owner_lets_it_in(&main, &mut spare, &first).await;
    let second = joining::it_gets_a_copy(&main, &spare, &phone, &mut camera, &first).await;
    let (third, camera) = taking_over::the_spare_takes_over(&mut main, &spare, &phone, camera).await;
    let camera = taking_over::the_main_one_is_back(&mut main, &spare, &phone, camera, &first, &third).await;
    main_one::a_restart_changes_nothing(&mut main, &spare, camera).await;
    let (id, mut camera) = main_one::the_owner_changes_the_main_one(&main, &spare, &phone).await;
    leaving::the_owner_takes_it_out(&main, &spare, id, &second).await;
    phone.records(&mut camera, DAY + 240_000).await;
}
