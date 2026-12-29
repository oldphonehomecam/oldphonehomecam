//! What a viewer asks for, and what an owner has done.

use domain::{CameraSettings, Ms, Retention, WifiLogin};
use serde::{Deserialize, Serialize};

/// Questions a viewer asks a store; answered with [`Msg::Reply`].
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(tag = "q", rename_all = "snake_case")]
pub enum Query {
    /// homes this store has (a server: all; a home computer: its own) with their cameras
    Homes,
    /// recording records of a camera in a time range
    Recordings {
        home_id: String,
        camera: String,
        from: Ms,
        to: Ms,
    },
    /// between-recording stills of a camera in a time range
    Stills {
        home_id: String,
        camera: String,
        from: Ms,
        to: Ms,
    },
    /// day recaps of a camera (picture and video pieces) whose day starts in a time range
    Recaps {
        home_id: String,
        camera: String,
        from: Ms,
        to: Ms,
    },
    /// all pieces of one recording (init and chunks in order)
    RecordingPieces {
        home_id: String,
        camera: String,
        recording: String,
    },
    /// how the home is doing: disks, cameras, the link to the server ([`Health`])
    Health { home_id: String },
    /// the bytes of a piece, sent as binary frames with the hash as id
    Fetch { hash: String },
    /// a home's day as our server sums it up, for a day in the home's time zone (`2026-12-19`):
    /// a [`DayRecap`], or null when there is none. Only a server answers it.
    DayRecap { home_id: String, day: String },
}

/// Owner actions; refused unless the connection is the owner's.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(tag = "a", rename_all = "snake_case")]
pub enum Action {
    /// prove ownership on this connection (LAN: checked against the home computer's own password)
    Login {
        password: String,
        #[serde(default)]
        code: String,
    },
    /// prove ownership again with the token a LAN `Login` replied with (kept by the browser)
    Resume {
        token: String,
    },
    SetCamera {
        camera: String,
        name: String,
        settings: CameraSettings,
    },
    RemoveCamera {
        camera: String,
    },
    /// let a new camera's recordings in
    ApproveCamera {
        camera: String,
    },
    DeleteRecording {
        home_id: String,
        camera: String,
        recording: String,
    },
    /// where the home's video is kept, and for how long
    SetRetention {
        home_id: String,
        retention: Retention,
    },
    /// let another computer into the home, let it go, or make it the main one
    Computer {
        home_id: String,
        computer: String,
        what: ComputerAct,
    },
    /// play this (see [`voice`]) on a camera; done once it starts to play. It's kept nowhere.
    Say {
        home_id: String,
        camera: String,
        sound: String,
        /// percent; none: as the camera's settings say
        #[serde(default, skip_serializing_if = "Option::is_none")]
        volume: Option<u8>,
    },
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ComputerAct {
    Approve,
    Remove,
    Main,
}

/// Ready-made cameras on the home's network (RTSP), which the home computer records itself. The
/// owner asks at home only: their passwords stay on the home computer, so this isn't an [`Action`],
/// which the server passes on.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(tag = "w", rename_all = "snake_case")]
pub enum WifiAct {
    /// look for them on the network: a list of [`WifiFound`]
    Find,
    /// what a camera (or a recorder with several) shows with this login: [`WifiLook`]
    Look { address: String, login: WifiLogin },
    /// record this view from now on, as a camera of the home: its id. With `camera`, a new login
    /// for one the home has.
    Add {
        view: String,
        /// [`WifiView::small`]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        small: Option<String>,
        size: (u32, u32),
        login: WifiLogin,
        name: String,
        camera: Option<String>,
    },
    /// the ones the home has: a list of [`WifiCamera`]
    List,
}
