//! Does what the exchange with the home computer says.

use crate::actions::filming::linked::welcome;
use crate::actions::filming::send_pieces::{count, send_wanted, sent};
use crate::actions::filming::status::Status;
use crate::actions::filming::uploader::Uploader;
use crate::adapters::clock::sleep;
use crate::adapters::link::Link;
use crate::adapters::outbox::waiting::Entry;
use crate::adapters::speaker::Speaker;
use crate::locales::{fill, w};
use crate::models::filming::{Conn, Why};
use crate::models::sound::SpeakError;
use leptos::prelude::*;
use protocol::Msg;
use recorder::upload::{Step, Upload};
use std::rc::Rc;

impl Uploader {
    /// Do what the exchange says; whether the link goes on.
    pub(crate) async fn take(&mut self, link: &Rc<Link>, up: &mut Upload<Entry>, step: Step<Entry>) -> bool {
        let status = self.status;
        match step {
            Step::Prove(nonce) => match self.key.sign(&nonce).await {
                Ok(sig) => {
                    let _ = link.send(&Msg::Proof { sig });
                }
                Err(e) => {
                    status.conn.set(Conn::Refused(fill(
                        w().camera.this_device_couldnt_prove_it,
                        &[("e", &e)],
                    )));
                    return false;
                }
            },
            Step::Welcome {
                home_name, settings, ..
            } => {
                self.approving = false;
                status.conn.set(Conn::In(home_name));
                welcome(&self.me, link, settings);
            }
            Step::Send(wanted) => send_wanted(&self.outbox, link, up, wanted).await,
            Step::Done { pieces, prune } => sent(&self.outbox, status, pieces, prune).await,
            Step::Live(on) => {
                self.me.borrow_mut().rec.set_live(on);
                status.live.set(on);
            }
            Step::Say { id, volume, pcm } => {
                if let Some(s) = self.speaker.clone() {
                    // waiting for the browser's word holds nothing else back
                    wasm_bindgen_futures::spawn_local(speak(s, link.clone(), status, id, volume, pcm));
                }
            }
            Step::Forget(recording) => {
                let _ = self.outbox.forget(&recording).await;
                count(&self.outbox, status).await;
            }
            Step::Replaced => {
                self.me.borrow_mut().fail(Why::Replaced);
                return false;
            }
            Step::Removed => {
                self.me.borrow_mut().fail(Why::Removed);
                return false;
            }
            Step::Refused {
                status: why,
                approving,
                wait_s,
            } => {
                self.approving = approving;
                status.conn.set(if approving {
                    Conn::Waiting
                } else {
                    Conn::Refused(why.trim_start_matches("the home computer refused: ").to_string())
                });
                sleep(wait_s as i32 * 1000).await;
                return false;
            }
            // the browser checks the page's certificate itself
            Step::Home(_) | Step::Nothing => {}
        }
        true
    }
}

/// Play what the owner says, and tell the home how that went.
pub(crate) async fn speak(speaker: Rc<Speaker>, link: Rc<Link>, status: Status, id: u32, volume: u8, pcm: Vec<i16>) {
    let error = speaker.play(&pcm, volume).await.err();
    let plays = error.is_none();
    status.needs_tap.try_set(matches!(error, Some(SpeakError::NeedsTap)));
    let error = error.map(SpeakError::wire_text);
    let _ = link.send(&Msg::Said(protocol::Said { id, error }));
    if plays {
        status.speaking.try_set(true);
        sleep((pcm.len() as f64 / f64::from(protocol::voice::RATE) * 1000.0) as i32).await;
        status.speaking.try_set(false);
    }
}
