//! The words for each state.

use crate::models::sign::{Home, Sign, State};

pub(crate) fn sign(camera: Option<bool>, home: Option<Home>) -> Sign {
    Sign {
        state: State { camera, home },
        camera_name: "Kitchen".into(),
        page: String::new(),
    }
}

pub(crate) fn flat(online: u64, cameras: u64, waiting: u64) -> Home {
    Home {
        name: "Our flat".into(),
        cameras,
        online,
        waiting,
        spare: false,
    }
}

#[test]
fn words() {
    assert_eq!(
        sign(Some(true), Some(flat(1, 2, 0))).headline(),
        "● Kitchen camera is on"
    );
    assert_eq!(sign(Some(true), None).headline(), "● Kitchen camera is on");
    assert_eq!(sign(Some(false), None).headline(), "homecam isn't running");
    assert_eq!(
        sign(Some(false), Some(flat(0, 0, 0))).headline(),
        "Kitchen camera is off"
    );
    assert_eq!(sign(None, Some(flat(0, 0, 0))).headline(), "homecam · Our flat");
    assert_eq!(
        sign(None, Some(flat(2, 2, 1))).home_line(),
        "Our flat · 2 cameras online, 1 waiting to join"
    );
    assert_eq!(
        sign(None, Some(flat(1, 3, 0))).home_line(),
        "Our flat · 1 of 3 cameras online"
    );
    assert_eq!(sign(None, Some(flat(0, 0, 0))).home_line(), "Our flat · no cameras yet");
}
