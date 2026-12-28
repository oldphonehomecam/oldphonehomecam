//! One download of a thing at a time: whoever asks while it is on its way waits for the same answer.

use futures::channel::oneshot;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// What is on its way, by key, with whoever waits for it.
pub(crate) struct Downloads<T> {
    waiting: Rc<RefCell<HashMap<String, Vec<oneshot::Sender<T>>>>>,
}

/// Who downloads: the first to ask, or someone already on it.
pub(crate) enum Turn<T> {
    /// Download it, then give the answer to the ticket.
    Download(Ticket<T>),
    /// Wait for the answer; cancelled when the one downloading gave up, so ask again.
    Wait(oneshot::Receiver<T>),
}

/// The right to download a key; dropped without an answer, it lets the others ask again.
pub(crate) struct Ticket<T> {
    waiting: Rc<RefCell<HashMap<String, Vec<oneshot::Sender<T>>>>>,
    key: String,
}

impl<T: Clone> Downloads<T> {
    pub(crate) fn new() -> Self {
        Self { waiting: Rc::default() }
    }

    pub(crate) fn ask(&self, key: &str) -> Turn<T> {
        let mut m = self.waiting.borrow_mut();
        if let Some(w) = m.get_mut(key) {
            let (tx, rx) = oneshot::channel();
            w.push(tx);
            return Turn::Wait(rx);
        }
        m.insert(key.to_string(), vec![]);
        Turn::Download(Ticket {
            waiting: self.waiting.clone(),
            key: key.to_string(),
        })
    }
}

impl<T: Clone> Ticket<T> {
    /// The download is over: everyone waiting gets its answer.
    pub(crate) fn finish(self, answer: &T) {
        let waiting = self.waiting.borrow_mut().remove(&self.key).unwrap_or_default();
        for tx in waiting {
            let _ = tx.send(answer.clone());
        }
    }
}

impl<T> Drop for Ticket<T> {
    fn drop(&mut self) {
        // after finish this finds nothing; otherwise the waiting are cancelled
        self.waiting.borrow_mut().remove(&self.key);
    }
}
