//! How large a piece may be.

/// The largest piece of each kind a store accepts: pieces are held in memory until complete, so
/// this bounds what one sender can make a home computer on a small machine hold.
pub const fn max_size(kind: domain::Kind) -> u64 {
    use domain::Kind;
    match kind {
        Kind::Chunk | Kind::RecapVideo => 16 << 20,
        Kind::Init | Kind::Recording => 256 << 10,
        _ => 4 << 20,
    }
}
