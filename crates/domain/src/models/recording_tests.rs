use crate::*;

#[test]
fn what_was_seen_counts_and_older_records_stay_as_they_were() {
    let old = r#"{"id":"p1","home_id":"h","camera":"c","start":1,"end":2,"open":false,"rev":1,"kind":"motion","peak_pct":5.0,"moving_frames":9,"boxes":[],"picture":null,"codec":null,"width":0,"height":0}"#;
    let p: Recording = serde_json::from_str(old).unwrap();
    assert_eq!(serde_json::to_string(&p).unwrap(), old);
    let with = |pct: f32, seen: &[(Subject, f32)]| Recording {
        peak_pct: pct,
        recognition: Some(Recognition {
            by: "m".into(),
            sightings: seen
                .iter()
                .map(|&(subject, sure)| Sighting {
                    subject,
                    sure,
                    area: [0.0; 4],
                })
                .collect(),
        }),
        ..p.clone()
    };
    let (cat, blanket, light) = (with(5.0, &[(Subject::Pet, 0.6)]), with(9.0, &[]), with(95.0, &[]));
    assert!(cat.worth() > p.worth() && p.worth() > blanket.worth());
    assert!(cat.worth() > light.worth(), "{} {}", cat.worth(), light.worth());
    assert!(light.is_nothing() && !cat.is_nothing() && !p.is_nothing());
    assert!(
        with(20.0, &[(Subject::Pet, 0.6)]).worth() > with(2.0, &[(Subject::Pet, 0.9)]).worth(),
        "a cat's jump before one far away"
    );
    // a kind from a newer home computer
    let s: Sighting = serde_json::from_str(r#"{"subject":"fox","sure":0.5,"area":[0,0,1,1]}"#).unwrap();
    assert_eq!(s.subject, Subject::Other);
}
