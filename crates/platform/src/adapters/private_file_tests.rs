//! Private files are whole, and private.

use crate::*;

#[test]
fn a_private_file_is_written_whole_and_over_an_old_one() {
    let dir = std::env::temp_dir().join(format!("os-private-{}", std::process::id()));
    private_dir(&dir).unwrap();
    let f = dir.join("x");
    write_private(&f, b"a longer first text").unwrap();
    write_private(&f, b"short").unwrap();
    assert_eq!(std::fs::read(&f).unwrap(), b"short");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        use std::path::Path;
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(&dir), mode(&f)), (0o700, 0o600));
    }
    std::fs::remove_dir_all(dir).unwrap();
}
