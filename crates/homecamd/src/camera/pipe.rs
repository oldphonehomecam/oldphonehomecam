//! A second way out of ffmpeg, next to its output: where it writes the pictures. A named pipe on
//! Linux; on Windows, whose named pipes are another thing, a connection inside this computer.
//! Both have:
//! - `new`: in the camera's own folder;
//! - `name`: what ffmpeg writes to;
//! - `read`: waits until ffmpeg opens it;
//! - `let_go`: ffmpeg is gone, and a `read` that still waits for it ends, with nothing.

#[cfg(unix)]
mod here {
    use std::fs::{File, OpenOptions};
    use std::io::Read;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::OpenOptionsExt;
    use std::path::{Path, PathBuf};

    pub struct Pipe(PathBuf);

    impl Pipe {
        pub fn new(dir: &Path) -> std::io::Result<Self> {
            let fifo = dir.join("pictures.fifo");
            let _ = std::fs::remove_file(&fifo);
            let path = std::ffi::CString::new(fifo.as_os_str().as_bytes())?;
            // SAFETY: `path` is a NUL-terminated string that outlives the call
            if unsafe { libc::mkfifo(path.as_ptr(), 0o600) } != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(Self(fifo))
        }

        pub fn name(&self) -> String {
            self.0.to_string_lossy().into_owned()
        }

        pub fn read(&self) -> std::io::Result<impl Read + use<>> {
            File::open(&self.0)
        }

        pub fn let_go(&self) {
            let _ = OpenOptions::new().write(true).custom_flags(libc::O_NONBLOCK).open(&self.0);
        }
    }

    impl Drop for Pipe {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
}

#[cfg(windows)]
mod here {
    use std::io::Read;
    use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
    use std::path::Path;

    pub struct Pipe(TcpListener, SocketAddr);

    impl Pipe {
        pub fn new(_: &Path) -> std::io::Result<Self> {
            let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
            let at = l.local_addr()?;
            Ok(Self(l, at))
        }

        pub fn name(&self) -> String {
            format!("tcp://{}", self.1)
        }

        pub fn read(&self) -> std::io::Result<impl Read + use<>> {
            Ok(self.0.accept()?.0)
        }

        pub fn let_go(&self) {
            let _ = TcpStream::connect(self.1);
        }
    }
}

pub use here::Pipe;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::sync::Arc;

    #[test]
    fn a_reader_does_not_wait_for_an_ffmpeg_that_failed() {
        let dir = std::env::temp_dir().join(format!("homecam-pipe-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pipe = Arc::new(Pipe::new(&dir).unwrap());
        let p = pipe.clone();
        let reader = std::thread::spawn(move || {
            let mut got = vec![];
            p.read().unwrap().read_to_end(&mut got).unwrap();
            got
        });
        std::thread::sleep(std::time::Duration::from_millis(100));
        pipe.let_go();
        assert_eq!(reader.join().unwrap(), b"");
        drop(pipe);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
