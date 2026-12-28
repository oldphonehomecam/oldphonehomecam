//! What the home says and hears on its own network (mDNS): the computer in charge announces the
//! home, so that phones find it with no address typed (`_homecam._tcp`); a home's computers, when
//! there are several, announce themselves to each other (`_homecam-computer._tcp`).

pub mod announce;
pub mod computers;
pub mod find;
