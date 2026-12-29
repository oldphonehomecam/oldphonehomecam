//! The home this device records for, or why there is none yet.

use crate::actions::filming::left_camera::ON;
use crate::actions::filming::pair_link::{PAIRED_HOME, PairLink};
use crate::actions::filming::status::Status;
use crate::actions::state::use_home::Homes;
use crate::adapters::storage;
use crate::locales::w;
use crate::models::camera_page::Lacks;
use crate::models::filming::Conn;
use leptos::prelude::*;
use protocol::answers::Found;

pub(crate) fn another_home(a: Option<&Option<Found>>, b: Option<&Option<Found>>) -> bool {
    let key =
        |f: Option<&Option<Found>>| f.map(|f| f.as_ref().map(|f| (f.id.clone(), f.name.clone(), f.secure.clone())));
    key(a) != key(b)
}

/// Follow why there is no home to record for yet.
pub(crate) fn follow_lacks(found: Homes, down: RwSignal<bool>, lan: Memo<bool>, pair: PairLink) -> Memo<Option<Lacks>> {
    let (searched, signed_in, homes) = (found.searched, found.signed_in, found.found);
    // it was on when this page went away: it goes on without a login, as it did
    let was_on = StoredValue::new(storage::local_get(ON).as_deref() == Some("1"));
    Memo::new(move |_| {
        if pair.pairing.get() {
            return Some(Lacks::Searching);
        }
        if pair.paired.get().is_some() {
            return None;
        }
        let home_id = found.chosen.get();
        let was_paired = |id: &str| storage::local_get(PAIRED_HOME).as_deref() == Some(id);
        let ready_without_login =
            |h: &Option<Found>| h.as_ref().is_some_and(|s| was_on.get_value() || was_paired(&s.id));
        let known = |id: &str| homes.with(|v| v.iter().any(|h| h.id == id));
        if !searched.get() && !down.get() {
            // one that was on needn't wait for the list
            return (!ready_without_login(&home_id)).then_some(Lacks::Searching);
        }
        if down.get() {
            return (!ready_without_login(&home_id)).then_some(Lacks::Down);
        }
        if lan.get() {
            return homes.with(Vec::is_empty).then_some(Lacks::NotFound);
        }
        if !signed_in.get() {
            return (!ready_without_login(&home_id)).then_some(Lacks::Login);
        }
        match home_id {
            Some(s) if known(&s.id) || homes.with(Vec::is_empty) => None,
            Some(_) => Some(Lacks::Foreign),
            None if homes.with(Vec::is_empty) => Some(Lacks::NoHome),
            None => Some(Lacks::Pick),
        }
    })
}

/// Follow the home this device records for.
pub(crate) fn follow_home(
    found: Homes,
    on: RwSignal<bool>,
    lacks: Memo<Option<Lacks>>,
    pair: PairLink,
) -> Memo<Option<Found>> {
    let homes = found.found;
    let find = move |was: Option<&Option<Found>>| {
        // a camera that is on keeps its home
        if on.get() {
            return was.cloned().flatten();
        }
        if lacks.get().is_some() {
            // the page stays while it asks again, or after a stop, without one
            return None;
        }
        if let Some(p) = pair.paired.get() {
            return Some(p);
        }
        // the home computer has one home, whatever an old link says
        if found.lan.get() {
            homes.with(|v| v.first().cloned())
        } else {
            found.chosen.get()
        }
    };
    Memo::new_with_compare(find, another_home)
}

/// Follow what people call that home.
pub(crate) fn follow_home_name(
    home: Memo<Option<Found>>,
    homes: ReadSignal<Vec<Found>>,
    status: Status,
) -> Memo<String> {
    Memo::new(move |_| {
        if let Conn::In(h) = status.conn.get() {
            return h;
        }
        let Some(h) = home.get() else { return String::new() };
        let key = format!("hc_home:{}", h.id);
        // before the list comes a home has only its id, which says nothing to people
        if h.name == h.id && !homes.with(|v| v.iter().any(|x| x.id == h.id)) {
            return storage::local_get(&key).unwrap_or_else(|| w().camera_page.your_home.into());
        }
        storage::local_set(&key, &h.name);
        h.name
    })
}
