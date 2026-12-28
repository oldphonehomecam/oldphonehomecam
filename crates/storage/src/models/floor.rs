//! How much of the disk stays free.

/// The free-space floor: the larger of 10% of the disk and 20 GB.
pub fn default_floor(total: u64) -> u64 {
    (total / 10).max(20 << 30)
}
