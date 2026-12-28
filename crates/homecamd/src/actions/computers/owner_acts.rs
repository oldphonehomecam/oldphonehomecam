//! The owner lets a computer in, takes one out, or makes one the main.

use protocol::computer::{ComputerMsg, NotIn};
use protocol::{ComputerAct, Reason};

use crate::actions::computers::records::records;
use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::http::connection::Out;
use crate::models::computers::RECORD;

impl ThisComputer {
    /// The owner lets one in, takes one out, or makes one the main.
    pub(crate) fn act_on_computer(&self, id: &str, what: ComputerAct) -> Result<(), Reason> {
        let me = &self.computers;
        match what {
            ComputerAct::Approve => {
                let asks = me.pending.lock().expect("pending lock");
                asks.get(id).ok_or(Reason::NotAsking)?.yes.send_replace(Some(true));
            }
            ComputerAct::Remove => {
                if let Some(p) = me.pending.lock().expect("pending lock").get(id) {
                    p.yes.send_replace(Some(false));
                    return Ok(());
                }
                if self.get("main").as_deref() == Some(id) {
                    return Err(Reason::IsMain);
                }
                if id == me.key.id {
                    return Err(Reason::IsInCharge);
                }
                {
                    let mut st = self.store.lock().expect("store lock");
                    st.delete_key(&format!("{RECORD}{id}"))
                        .and_then(|()| st.remove_computer(id))
                        .map_err(Reason::failed)?;
                }
                let gone = me.live.lock().expect("live lock").remove(id);
                if let Some(say) = gone.and_then(|l| l.say) {
                    let _ = say.send(Out::Text(ComputerMsg::Refused { why: NotIn::Removed }.to_json()));
                }
            }
            ComputerAct::Main => {
                if !records(self).contains_key(id) {
                    return Err(Reason::NoSuchComputer);
                }
                self.store
                    .lock()
                    .expect("store lock")
                    .set("main", id)
                    .map_err(Reason::failed)?;
            }
        }
        self.health_changed.notify_one();
        Ok(())
    }
}
