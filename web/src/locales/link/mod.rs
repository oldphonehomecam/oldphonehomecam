//! Linking a home computer by code (`/link`).

pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod pt;

pub struct Link {
    pub title: &'static str,
    pub lead: &'static str,
    pub code_label: &'static str,
    pub code_placeholder: &'static str,
    pub submit: &'static str,
    pub linking: &'static str,
    pub linked_title: &'static str,
    pub linked_detail: &'static str,
    pub enter_code: &'static str,
    pub link_home: &'static str,
}
