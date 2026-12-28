//! Two computers of the home, connected: until one hangs up or goes quiet.

use std::collections::HashSet;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;

use shared::clock::now_ms;
use shared::receive_pieces::Inbox;
use tokio::sync::mpsc;

use crate::actions::computers::records::records;
use crate::actions::computers::talk::send_as_asked::send_as_asked;
use crate::actions::state::computers::Live;
use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::computers::wire::Wire;
use crate::models::computers::Beat;

/// Two computers of the home, connected: until one hangs up or goes quiet.
pub(crate) struct Talk<'a> {
    pub(crate) computer: &'a Arc<ThisComputer>,
    pub(crate) id: &'a str,
    pub(crate) connection: u64,
    pub(crate) w: Wire,
    /// pieces to send as asked, by their own task
    pub(crate) fetch: mpsc::UnboundedSender<Vec<String>>,
    pub(crate) inbox: Inbox,
    /// of the pieces on their way here: the server has them
    pub(crate) sent: HashSet<String>,
    /// offered, and not acknowledged yet
    pub(crate) inflight: HashSet<String>,
    /// asked for, and not here any more
    pub(crate) gone: mpsc::UnboundedReceiver<String>,
    pub(crate) progress: Instant,
    /// the last change of settings told
    pub(crate) told: i64,
    pub(crate) beat_at: Instant,
    pub(crate) secrets_at: Option<Instant>,
}

pub(crate) async fn talk(computer: &Arc<ThisComputer>, id: &str, w: Wire) {
    let me = &computer.computers;
    let name = records(computer)
        .get(id)
        .map_or_else(|| id.to_string(), |c| c.name.clone());
    eprintln!("homecamd: connected with {name}, another computer of this home");
    let connection = me.connections.fetch_add(1, Ordering::Relaxed);
    {
        let mut live = me.live.lock().expect("live lock");
        let l = live.entry(id.to_string()).or_insert_with(|| Live {
            say: None,
            connection,
            heard: Instant::now(),
            heard_ms: now_ms(),
            synced: false,
            beat: Beat::default(),
        });
        (l.say, l.connection, l.heard, l.synced) = (Some(w.say.clone()), connection, Instant::now(), false);
    }
    let (fetch, gone, fetcher) = send_as_asked(computer, w.send.clone());
    let mut t = Talk {
        computer,
        id,
        connection,
        w,
        fetch,
        inbox: Inbox::default(),
        sent: HashSet::new(),
        inflight: HashSet::new(),
        gone,
        progress: Instant::now(),
        told: 0,
        beat_at: Instant::now(),
        secrets_at: None,
    };
    t.run().await;
    fetcher.abort();
    if let Some(l) = me
        .live
        .lock()
        .expect("live lock")
        .get_mut(id)
        .filter(|l| l.connection == connection)
    {
        l.say = None;
    }
    computer.health_changed.notify_one();
    eprintln!("homecamd: {name} hung up");
}
