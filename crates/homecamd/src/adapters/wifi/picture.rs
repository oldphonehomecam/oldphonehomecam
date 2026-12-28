//! The first picture of a camera's video.

use std::process::Stdio;
use std::time::Duration;

use base64::prelude::{Engine, BASE64_STANDARD};
use domain::{WifiLogin, WifiTrouble};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::config::ffmpeg::ffmpeg;
use crate::models::rtsp::address;
use crate::models::rtsp::complaints;

/// The first picture of a video, small enough for the page (a JPEG, base64), and the video's size.
pub(crate) async fn picture(view: &str, login: &WifiLogin) -> Result<((u32, u32), String), WifiTrouble> {
    let list = address::list(view, login).map_err(|_| WifiTrouble::NoVideo)?;
    let mut cmd = tokio::process::Command::new(ffmpeg());
    cmd.args(["-hide_banner", "-loglevel", "warning", "-nostdin"])
        .args(address::args(true));
    // the size comes with the second output, on the messages: "#dimensions 0: 1920x1080"
    cmd.args([
        "-filter_complex",
        "[0:v]split=2[a][b];[a]scale='min(640,iw)':-2:out_range=full,format=yuvj420p[small]",
    ]);
    cmd.args([
        "-map",
        "[small]",
        "-frames:v",
        "1",
        "-c:v",
        "mjpeg",
        "-q:v",
        "5",
        "-f",
        "mjpeg",
        "pipe:1",
        "-map",
        "[b]",
        "-frames:v",
        "1",
        "-f",
        "framecrc",
        "pipe:2",
    ]);
    let child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn();
    let mut child = child.map_err(|e| {
        eprintln!("homecamd: ffmpeg: {e}");
        WifiTrouble::NoVideo
    })?;
    let (mut to, mut out, mut err) = (
        child.stdin.take().expect("a pipe"),
        child.stdout.take().expect("a pipe"),
        child.stderr.take().expect("a pipe"),
    );
    let all = tokio::time::timeout(Duration::from_secs(20), async {
        let _ = to.write_all(list.as_bytes()).await;
        drop(to);
        let (mut jpeg, mut said) = (vec![], vec![]);
        let _ = tokio::join!(out.read_to_end(&mut jpeg), err.read_to_end(&mut said));
        let _ = child.wait().await;
        (jpeg, String::from_utf8_lossy(&said).into_owned())
    });
    let Ok((jpeg, said)) = all.await else {
        return Err(WifiTrouble::Away);
    };
    let size = said.lines().find_map(|l| {
        let (w, h) = l.strip_prefix("#dimensions 0: ")?.split_once('x')?;
        Some((w.parse().ok()?, h.trim().parse().ok()?))
    });
    match size {
        Some(size) if !jpeg.is_empty() => Ok((size, BASE64_STANDARD.encode(jpeg))),
        _ => Err(said
            .lines()
            .find_map(complaints::trouble)
            .unwrap_or(WifiTrouble::NoVideo)),
    }
}
