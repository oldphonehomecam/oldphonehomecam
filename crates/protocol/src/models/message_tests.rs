use crate::*;

#[test]
fn messages_are_tagged_json() {
    let m = Msg::Want {
        hashes: vec!["ab".into()],
    };
    assert_eq!(m.to_json(), r#"{"t":"want","hashes":["ab"]}"#);
    assert_eq!(Msg::from_json(&m.to_json()).unwrap(), m);
    let q = Msg::Query {
        id: 1,
        query: Query::Fetch { hash: "ab".into() },
    };
    assert_eq!(Msg::from_json(&q.to_json()).unwrap(), q);
    let json = serde_json::to_string(&Query::DayRecap {
        home_id: "home".into(),
        day: "2026-12-19".into(),
    })
    .unwrap();
    assert_eq!(json, r#"{"q":"day_recap","home_id":"home","day":"2026-12-19"}"#);
    // programs from before don't know it, and don't say it
    let old =
        r#"{"t":"welcome","home_id":"h","home_name":"Home","tz":"UTC","owner":false,"settings":null,"codecs":[]}"#;
    assert!(matches!(Msg::from_json(old), Ok(m @ Msg::Welcome { hour12: false, .. }) if m.to_json() == old));
}

#[test]
fn what_the_owner_says_travels_flat() {
    let say = Msg::Say(Say {
        id: 7,
        sound: "AA==".into(),
        volume: 70,
    });
    assert_eq!(say.to_json(), r#"{"t":"say","id":7,"sound":"AA==","volume":70}"#);
    let said = r#"{"t":"said","id":7}"#;
    assert_eq!(Msg::from_json(said), Ok(Msg::Said(Said { id: 7, error: None })));
    assert_eq!(Msg::Said(Said { id: 7, error: None }).to_json(), said);
}
