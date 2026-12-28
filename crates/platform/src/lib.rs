//! What Linux (and Android) and Windows each do their own way: disk space, this computer's name,
//! files for its user only, low priority, the network's size, local time. Everything else in the
//! workspace is the same code everywhere.

pub mod adapters;

pub use adapters::here::{
    disk_space, host_name, keep_awake, local_offset, lowest_priority, netmask, private_dir, private_file,
};
pub use adapters::{parent::end_with_parent, private_file::write_private};
