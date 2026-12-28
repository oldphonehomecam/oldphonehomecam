//! What the sign on the bar shows, and its words.

/// What the tray shows.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct State {
    /// this computer's webcam: None if it isn't set up here, else whether it is on
    pub camera: Option<bool>,
    /// the home, as the home computer says: None if the home computer doesn't answer
    pub home: Option<Home>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Home {
    pub name: String,
    pub cameras: u64,
    pub online: u64,
    pub waiting: u64,
    /// this computer keeps a copy; another one of the home is in charge
    pub spare: bool,
}

pub struct Sign {
    pub state: State,
    /// the webcam's name (`CAMERA_NAME`)
    pub camera_name: String,
    /// the home's page on this computer
    pub page: String,
}

/// "Kitchen camera", or "This computer's camera" when it has no name.
pub(crate) fn camera_label(name: &str) -> String {
    format!("{} camera", if name.is_empty() { "This computer's" } else { name })
}

impl Sign {
    pub(crate) fn camera(&self) -> String {
        camera_label(&self.camera_name)
    }

    /// The first line: what matters most.
    pub(crate) fn headline(&self) -> String {
        match (self.state.camera, &self.state.home) {
            (Some(true), _) => format!("● {} is on", self.camera()),
            (_, None) => "homecam isn't running".into(),
            (Some(false), _) => format!("{} is off", self.camera()),
            (None, Some(h)) => format!("homecam · {}", h.name),
        }
    }

    /// The home in one line.
    pub(crate) fn home_line(&self) -> String {
        let Some(h) = &self.state.home else {
            return "The home's page doesn't answer on this computer.".into();
        };
        if h.spare {
            return format!("{} · spare computer", h.name);
        }
        let cameras = match (h.online, h.cameras) {
            (_, 0) => "no cameras yet".to_string(),
            (1, 1) => "1 camera online".into(),
            (k, n) if k == n => format!("{n} cameras online"),
            (k, n) => format!("{k} of {n} cameras online"),
        };
        let waiting = match h.waiting {
            0 => String::new(),
            1 => ", 1 waiting to join".into(),
            w => format!(", {w} waiting to join"),
        };
        format!("{} · {cameras}{waiting}", h.name)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Look {
    /// a red dot
    Recording,
    /// a grey ring
    Running,
    /// an amber ring
    Down,
}
