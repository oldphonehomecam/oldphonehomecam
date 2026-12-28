//! The gray frame the detector looks at, its blocks, and what one frame showed.

/// Analysis frame width.
pub const W: usize = 320;

/// Analysis frame height.
pub const H: usize = 184;

/// Block size in pixels.
pub const B: usize = 8;

/// Blocks per row.
pub const GW: usize = W / B;

/// Blocks per column.
pub const GH: usize = H / B;

/// Blocks per frame.
pub const NB: usize = GW * GH;

/// What one frame showed.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    /// Something differs from the background.
    pub active: bool,
    /// ...and it is moving right now.
    pub moving: bool,
    /// Blocks in the changed areas.
    pub blocks: usize,
    /// Share of the watched frame that changed.
    pub frac: f32,
    /// Changed areas, in block coordinates: x0, y0, x1, y1 (inclusive).
    pub boxes: Vec<[usize; 4]>,
}

/// A box in block coordinates as fractions of the frame: x, y, w, h.
pub fn box_fraction(b: &[usize; 4]) -> [f64; 4] {
    [
        (b[0] * B) as f64 / W as f64,
        (b[1] * B) as f64 / H as f64,
        ((b[2] - b[0] + 1) * B) as f64 / W as f64,
        ((b[3] - b[1] + 1) * B) as f64 / H as f64,
    ]
}
