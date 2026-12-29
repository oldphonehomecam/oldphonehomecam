//! ffmpeg on a camera's streams.

use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::thread;

use crate::actions::camera::ffmpeg_args::{keep_output, look_output, QUIET};
use crate::actions::camera::listen::listen;
use crate::actions::camera::seen::Seen;
use crate::adapters::ffmpeg::pipe::Pipe;
use crate::adapters::programs::end;
use crate::models::rtsp::address;
use crate::models::rtsp::source::Source;

/// ffmpeg on one of the camera's streams. What it says is passed on without the login.
pub(crate) fn open(
    ffmpeg: &str,
    source: &Source,
    view: &str,
    out: &[String],
    seen: &Arc<Seen>,
    readers: &mut Vec<thread::JoinHandle<()>>,
) -> Result<Child, String> {
    let list = address::list(view, &source.login)?;
    let mut child = Command::new(ffmpeg)
        .args(QUIET)
        .args(["-threads", "1"])
        .args(address::args(false))
        .args(out)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start {ffmpeg}: {e}"))?;
    // closed once written: ffmpeg then knows it's the whole list. One that is gone already says why itself
    if let Some(mut to) = child.stdin.take() {
        let _ = to.write_all(list.as_bytes());
    }
    if let Some(said) = child.stderr.take() {
        readers.push(listen(said, &source.login, seen));
    }
    Ok(child)
}

/// Whom to stop, whom too when the small stream has its own, and where the small pictures come through
/// when it hasn't.
type Opened = (Child, Option<Child>, Option<Arc<Pipe>>);

/// ffmpeg on the video to keep, and on the small one movement is looked for in.
pub(crate) fn open_both(
    ffmpeg: &str,
    dir: &Path,
    source: &Source,
    seen: &Arc<Seen>,
    readers: &mut Vec<thread::JoinHandle<()>>,
) -> Result<Opened, String> {
    let mut keep = keep_output();
    // When the camera has no separate sub-stream, emit both the copied main stream and the
    // 2 fps gray detection stream from a single ffmpeg process and RTSP session.
    if let Some(small) = source.small.as_deref() {
        let video = open(ffmpeg, source, &source.view, &keep, seen, readers)?;
        let look = look_output(&["pipe:1"]);
        let looker = match open(ffmpeg, source, small, &look, seen, readers) {
            Ok(l) => l,
            Err(e) => {
                let mut v = video;
                end(&mut v);
                return Err(e);
            }
        };
        Ok((video, Some(looker), None))
    } else {
        let pipe = Arc::new(Pipe::new(dir).map_err(|e| format!("no way for the pictures: {e}"))?);
        let to = pipe.name();
        keep.extend(look_output(&["-y", &to]));
        let video = open(ffmpeg, source, &source.view, &keep, seen, readers)?;
        Ok((video, None, Some(pipe)))
    }
}
