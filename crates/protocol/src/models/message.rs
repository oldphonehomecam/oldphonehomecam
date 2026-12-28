//! The messages between cameras, viewers, home computers and the cloud: JSON text frames.

use crate::models::cameras::Cameras;
use crate::models::reason::Reason;
use crate::models::request::{Action, Query, WifiAct};
use crate::models::role::Role;
use crate::models::say::{Said, Say};
use domain::{CameraRetention, CameraSettings, Health, Piece, Power};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Msg {
    /// first message on every connection
    Hello {
        role: Role,
        version: u32,
        home_id: String,
        /// a camera's id (its public key fingerprint) and display name
        #[serde(default)]
        camera: Option<String>,
        #[serde(default)]
        name: Option<String>,
        /// codecs this device can decode (viewers) or encode (cameras), `WebCodecs` strings
        #[serde(default)]
        codecs: Vec<String>,
        /// a browser camera's public key (P-256, raw, hex); its id is `k-` and the first 24 hex digits of its SHA-256
        #[serde(default, skip_serializing_if = "Option::is_none")]
        key: Option<String>,
        /// a camera's first ask since a person started it (not a reconnect): one the owner
        /// removed may ask to join again
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        fresh: bool,
        /// a camera that can play what the owner says ([`Msg::Say`])
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        talks: bool,
    },
    /// the home computer asks a camera to sign this to prove it holds its key
    Challenge {
        nonce: String,
    },
    /// the camera's signature of `homecam-camera:` + the nonce (P-256 ECDSA with SHA-256, r||s, hex)
    Proof {
        sig: String,
    },
    /// this camera connected again elsewhere (another tab, window or device): stop here
    Replaced,
    /// the store's answer to Hello
    Welcome {
        home_id: String,
        home_name: String,
        tz: String,
        owner: bool,
        settings: Option<CameraSettings>,
        codecs: Vec<String>,
        /// as [`HomeInfo::hour12`]
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        hour12: bool,
    },
    /// home computer -> camera: the certificates (SHA-256) of the home's computers. Sent after `Welcome` and
    /// when one joins or goes: a camera sends to these only
    Home {
        certificates: Vec<String>,
    },
    /// "I have these pieces"; the receiver answers with Want
    Have {
        pieces: Vec<Piece>,
    },
    Want {
        hashes: Vec<String>,
    },
    /// stored durably; the sender may drop its copy
    Ack {
        hashes: Vec<String>,
    },
    /// a viewer wants (on) or no longer wants (off) live video of a camera
    Watch {
        home_id: String,
        camera: String,
        on: bool,
    },
    Query {
        id: u32,
        query: Query,
    },
    Reply {
        id: u32,
        ok: bool,
        #[serde(default)]
        error: Option<Reason>,
        #[serde(default)]
        data: serde_json::Value,
    },
    Do {
        id: u32,
        action: Action,
    },
    /// the owner at home, about Wi-Fi cameras; answered with [`Msg::Reply`]
    Wifi {
        id: u32,
        what: WifiAct,
    },
    /// why the connection ends
    Error {
        reason: Reason,
    },
    /// server -> home computer: the owner's password verifier (PHC string), so owner actions on the LAN
    /// also work while the internet is down
    Owner {
        verifier: String,
    },
    /// home computer -> server: the home's cameras and the codecs its viewers can decode, on connect
    /// and whenever they change
    Cameras(Cameras),
    /// home computer -> server: how the home is doing, once a minute
    Health(Health),
    /// camera -> home computer: its battery and heat, when they change
    Power(Power),
    /// the owner deleted this recording: drop whatever of it you have. Passed between the home computer and
    /// the server both ways, and from the home computer to the camera; sent again on each (re)connect
    /// for the deletes of the last days.
    Forget {
        camera: String,
        recording: String,
    },
    /// home computer -> camera: keep your videos once sent, within these limits (the home's storage
    /// setting ticks Camera), or not (`None`). Sent after `Welcome` and when it changes.
    CameraRetention {
        retention: Option<CameraRetention>,
    },
    /// home computer -> camera: play this now
    Say(Say),
    /// camera -> home computer: the answer to `Say`, once it starts to play
    Said(Said),
}
