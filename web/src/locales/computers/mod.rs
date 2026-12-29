//! The home's computers.

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Computers {
    pub compare_code: &'static str,
    pub copy_up_to_date: &'static str,
    pub copying_to_go: &'static str,
    pub free: &'static str,
    pub home_computers: &'static str,
    pub is_the_main_computer_now: &'static str,
    pub joined: &'static str,
    pub let_it_in: &'static str,
    pub main_computer: &'static str,
    pub main_computer_not_in_charge: &'static str,
    pub main_hint: &'static str,
    pub make_it_the_main_computer: &'static str,
    pub no: &'static str,
    pub not_connected: &'static str,
    pub offline: &'static str,
    pub spare: &'static str,
    pub spare_hint: &'static str,
    pub spare_in_charge: &'static str,
    pub status: &'static str,
    pub take_it_out: &'static str,
    pub take_out_hint: &'static str,
    pub that_didnt_work: &'static str,
    pub turned_away: &'static str,
    pub wants_to_join: &'static str,
    pub was_taken_out: &'static str,
}
