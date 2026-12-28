//! Draws a QR code.

/// The code's dark squares, as one path.
pub(crate) fn qr_path(rows: &[String]) -> String {
    use std::fmt::Write as _;
    let mut d = String::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            if ch == b'1' {
                let _ = write!(d, "M{x},{y}h1v1h-1z");
            }
        }
    }
    d
}
