//! Where the home's computers answer, and which certificates they have.

use std::net::SocketAddr;

use protocol::Msg;

use crate::actions::computers::records::records;
use crate::actions::state::computers::Live;
use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::http::connection::Out;

impl ThisComputer {
    /// Where the others reach this computer.
    pub(crate) fn answers_at(&self) -> Option<String> {
        self.reach.serves.1.map(|a| {
            SocketAddr::new(if a.ip().is_unspecified() { self.lan_ip() } else { a.ip() }, a.port()).to_string()
        })
    }

    /// The certificates of the home's computers, this one's first; none without a secure page.
    pub(crate) fn certificates(&self) -> Vec<String> {
        let own = self.computers.certificate.clone();
        let mut v: Vec<String> = records(self)
            .into_iter()
            .filter(|(id, _)| *id != self.computers.key.id)
            .map(|(_, c)| c.certificate)
            .filter(|c| !c.is_empty() && *c != own)
            .collect();
        v.sort_unstable();
        std::iter::once(own).filter(|c| !c.is_empty()).chain(v).collect()
    }

    /// Tell the cameras here when the home's computers changed.
    pub(crate) fn tell_cameras(&self, told: &mut Vec<String>) {
        let now = self.certificates();
        if *told != now {
            let m = Msg::Home {
                certificates: now.clone(),
            }
            .to_json();
            for tx in self.online.senders().values() {
                let _ = tx.try_send(Out::Text(m.clone()));
            }
            *told = now;
        }
    }

    /// A page of the computer in charge, for a browser that opened this one: over HTTPS, or not.
    pub(crate) fn boss_url(&self, https: bool) -> Option<String> {
        let live = self.computers.live.lock().expect("live lock");
        // not one that just went quiet: its page wouldn't open
        let boss = live.values().find(|l| l.beat.charge && l.say.is_some())?;
        let want = if https { "https://" } else { "http://" };
        boss.beat.urls.iter().find(|u| u.starts_with(want)).cloned()
    }

    /// The pages of the home's other computers known now, the one in charge first: where its
    /// cameras may send when this one is off. The home's certificate is for all of them, so a
    /// browser camera gets each one's name before that computer uses it itself.
    pub(crate) fn all_urls(&self) -> Vec<String> {
        let domain = self
            .reach
            .named
            .lock()
            .expect("name lock")
            .as_ref()
            .filter(|(_, certs)| certs.has_cert())
            .map(|(d, _)| d.clone());
        let live = self.computers.live.lock().expect("live lock");
        let mut v: Vec<&Live> = live
            .values()
            .filter(|l| l.heard.elapsed() < self.computers.times.dead)
            .collect();
        v.sort_by_key(|l| !l.beat.charge);
        let named = |l: &Live| {
            let at: SocketAddr = l
                .beat
                .urls
                .iter()
                .find_map(|u| u.strip_prefix("https://")?.parse().ok())?;
            Some(format!(
                "https://{}:{}",
                crate::adapters::names::page_name::host(at.ip(), domain.as_deref()?)?,
                at.port()
            ))
        };
        let mut urls: Vec<String> = v
            .iter()
            .flat_map(|l| named(l).into_iter().chain(l.beat.urls.iter().cloned()))
            .collect();
        urls.dedup();
        urls
    }
}
