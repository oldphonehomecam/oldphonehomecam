//! A browser comes in: a viewer at once, a camera once it proved its key and the owner approved it.

use protocol::{Msg, Role};
use shared::{approvals, camera_key};
use storage::safe_id;

use crate::actions::page::connection::{Challenge, Conn};
use crate::adapters::http::connection::Out;

impl Conn {
    /// A viewer is in; a camera must first prove it holds its key.
    pub(crate) async fn hello(&mut self, role: Role, codecs: &[String], c: Challenge) -> bool {
        if !safe_id(&c.id) {
            return self.refuse("a device id (letters, digits, '-') is required").await;
        }
        if role == Role::Camera {
            // a camera is its key: prove it holds it
            if c.key.is_empty() || camera_key::camera_id(&c.key) != c.id {
                return self.refuse("this camera page is out of date: reload it").await;
            }
            self.say(Msg::Challenge { nonce: c.nonce.clone() }).await;
            self.challenge = Some(c);
            return true;
        }
        self.computer.saw_viewer(&c.id, codecs);
        self.role = Some(role);
        self.device = c.id;
        self.say(self.computer.welcome(self.owner, None)).await;
        true
    }

    /// The camera's proof: in if approved (the newest connection of a camera wins), else it waits.
    pub(crate) async fn proof(&mut self, sig: &str) -> bool {
        let Some(Challenge {
            nonce,
            id,
            label,
            key,
            asks_again,
            talks,
        }) = self.challenge.take()
        else {
            return false;
        };
        if !camera_key::camera_proof_ok(&key, &nonce, sig) {
            return self.refuse("the camera's key did not check out").await;
        }
        let computer = self.computer.clone();
        // the owner removed it: it stays out until a person starts it again (not a reconnect,
        // which would put it straight back on the waiting list)
        if !computer.may_ask(&id, asks_again) {
            eprintln!(
                "homecamd: camera {id} from {} was removed by the owner: refused",
                self.caller
            );
            return self.refuse("the owner removed this camera").await;
        }
        // from outside the home network (a home behind a proxy, `PUBLIC_URL`), only a camera the
        // owner approved already, here or by joining through the server: no waiting list
        if !self.lan && !approvals::approved(&computer.store.lock().expect("store lock"), &id) {
            return self.refuse("cameras must be on the home network").await;
        }
        let (name, settings, approved, new) = computer.camera_joins(&id, &label);
        if !approved {
            eprintln!(
                "homecamd: camera {id} ({name}) from {} waits for the owner's approval",
                self.caller
            );
            // the owner outside sees it now, not on the next minute's announce
            if new {
                computer.announce_cameras().await;
            }
            return self.refuse("waiting for the owner to approve this camera").await;
        }
        computer.voices.joined(&id, talks);
        // a reconnect, or another tab
        let old = computer
            .cameras
            .lock()
            .expect("cameras lock")
            .insert(id.clone(), self.tx.clone());
        if let Some(old) = old {
            let _ = old.send(Out::Text(Msg::Replaced.to_json())).await;
        }
        computer.health_changed.notify_one();
        eprintln!("homecamd: camera {id} ({name}) connected from {}", self.caller);
        self.role = Some(Role::Camera);
        self.device = id;
        self.say(computer.welcome(self.owner, Some(settings))).await;
        let certificates = computer.certificates();
        if !certificates.is_empty() {
            self.say(Msg::Home { certificates }).await;
        }
        computer.send_camera_retention(Some(&self.device)).await;
        for m in computer.recent_forgets(Some(&self.device)) {
            let _ = self.tx.send(Out::Text(m)).await;
        }
        computer.announce_cameras().await;
        true
    }
}
