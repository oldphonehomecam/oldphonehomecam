//! A pipe nobody writes to lets its reader go.

use std::io::Read;
use std::sync::Arc;

use crate::adapters::ffmpeg::pipe::Pipe;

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
