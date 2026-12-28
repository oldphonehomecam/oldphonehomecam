//! The program that started this one.

/// When this program is started by another one that holds its input open: end with it, however it
/// ends. `end` runs once that input closes.
pub fn end_with_parent(end: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
        end();
    });
}
