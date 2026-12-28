//! One sighting of each kind.

use domain::{Sighting, Subject};

use crate::services::sightings::{best, subject};

#[test]
fn the_surest_of_each_kind() {
    let s = |subject, sure| Sighting {
        subject,
        sure,
        area: [0.0; 4],
    };
    assert_eq!(
        best([s(Subject::Pet, 0.3), s(Subject::Person, 0.5), s(Subject::Pet, 0.8)]),
        [s(Subject::Pet, 0.8), s(Subject::Person, 0.5)]
    );
    assert_eq!(
        [0, 2, 14, 15, 16, 21, 56].map(subject),
        [
            Some(Subject::Person),
            Some(Subject::Vehicle),
            Some(Subject::Bird),
            Some(Subject::Pet),
            Some(Subject::Pet),
            Some(Subject::Pet),
            None
        ]
    );
}
