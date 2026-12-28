//! A computer is taken out of the home.

use protocol::{Action, ComputerAct};

use crate::computer::{Computer, TIMES};
use crate::soon;

/// And takes it out: it keeps its videos, and nothing that opens the home
pub async fn the_owner_takes_it_out(main: &Computer, spare: &Computer, id: String, second: &str) {
    main.owner()
        .await
        .act(Action::Computer {
            home_id: "home".into(),
            computer: id,
            what: ComputerAct::Remove,
        })
        .await
        .unwrap();
    soon("the spare is out", async || {
        spare.store().get("out").unwrap().is_some() && spare.store().get("owner").unwrap().is_none()
    })
    .await;
    let st = spare.store();
    assert_eq!(
        (st.get("owner").unwrap(), st.get_prefix("computer:").unwrap()),
        (None, vec![])
    );
    assert!(st.has(second).unwrap());
    tokio::time::sleep(TIMES.dead * 2).await;
    assert!(!spare.in_charge().await && main.in_charge().await);
    assert_eq!(main.health().await.computers, []);
}
