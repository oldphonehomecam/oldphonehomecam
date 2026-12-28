//! What every part of the app shares: the homes, the one being looked at, their pictures. It uses no
//! other folder of actions, so every one of them may use it.

pub(crate) mod computer_offline;
pub(crate) mod ctx;
pub(crate) mod home_ctx;
pub(crate) mod pictures;
pub(crate) mod use_home;
