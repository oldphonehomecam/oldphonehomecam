//! Pieces from the other computer.

use bytes::Bytes;
use protocol::computer::ComputerMsg;
use shared::disk_floor;

use crate::actions::computers::talk::connection::Talk;

impl Talk<'_> {
    pub(crate) fn have(&mut self, pieces: Vec<domain::Piece>, sent: &[String]) {
        let computer = self.computer;
        // it has them all: none to send back
        let offered: Vec<String> = pieces.iter().map(|p| p.hash.clone()).collect();
        // on a full disk, old video would only push out newer
        let since = {
            let mut st = computer.store.lock().expect("store lock");
            let _ = st.computer_has(self.id, &offered);
            let full =
                || storage::disk_space(st.root()).is_ok_and(|(free, total)| free < storage::default_floor(total));
            if full() {
                disk_floor::enforce_floor(&mut st);
                st.oldest_stored_video(&computer.home_id).ok().flatten()
            } else {
                None
            }
        };
        let (late, pieces): (Vec<_>, Vec<_>) = pieces
            .into_iter()
            .partition(|p| p.kind.is_video() && !p.held && since.is_some_and(|t| p.t0 < t));
        let (want, mut ack) = self
            .inbox
            .have(&computer.store, pieces, |p| p.home_id == computer.home_id, |p| p.held);
        ack.extend(late.into_iter().map(|p| p.hash));
        let _ = computer.store.lock().expect("store lock").mark_forwarded(sent);
        self.sent.extend(sent.iter().filter(|h| want.contains(h)).cloned());
        if !want.is_empty() {
            self.w.say(&ComputerMsg::Want { hashes: want });
        }
        if !ack.is_empty() {
            self.w.say(&ComputerMsg::Ack { hashes: ack });
        }
    }

    pub(crate) fn piece(&mut self, b: &Bytes) {
        let computer = self.computer;
        let Some((h, payload)) = protocol::decode_bin(b) else {
            return;
        };
        match self.inbox.frame(&computer.store, &h, payload) {
            Ok(Some(hash)) => {
                let one = [hash];
                {
                    let mut st = computer.store.lock().expect("store lock");
                    let _ = st.computer_has(self.id, &one);
                    if self.sent.remove(&one[0]) {
                        let _ = st.mark_forwarded(&one);
                    }
                }
                self.w.say(&ComputerMsg::Ack { hashes: one.into() });
                computer.forward.notify_one();
            }
            Ok(None) => {}
            Err(e) => eprintln!("homecamd: from another computer: {e}"),
        }
    }
}
