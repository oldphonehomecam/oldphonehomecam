//! Pieces put back together from their binary frames.

use crate::models::frame::Bin;

/// Collects the frames of pieces that arrive in order (each piece's frames in sequence; pieces
/// may interleave). Returns a piece's bytes once complete.
#[derive(Default)]
pub struct Assembler {
    pub(crate) open: std::collections::HashMap<String, Vec<u8>>,
}

impl Assembler {
    pub fn push(&mut self, h: &Bin, payload: &[u8]) -> Result<Option<(String, Vec<u8>)>, String> {
        if h.total > 512 << 20 {
            return Err(format!("piece {} too large: {} bytes", h.id, h.total));
        }
        let buf = if h.off == 0 {
            self.open
                .entry(h.id.clone())
                .or_insert_with(|| Vec::with_capacity((h.total as usize).min(16 << 20)))
        } else {
            self.open.entry(h.id.clone()).or_default()
        };
        if buf.len() as u64 != h.off {
            let have = buf.len();
            self.open.remove(&h.id);
            return Err(format!("piece {}: expected offset {have}, got {}", h.id, h.off));
        }
        buf.extend_from_slice(payload);
        if buf.len() as u64 >= h.total {
            let bytes = self.open.remove(&h.id).unwrap_or_default();
            return Ok(Some((h.id.clone(), bytes)));
        }
        Ok(None)
    }
}
