//! Starts the camera: the picture, the recording, the way to the home computer.

use crate::actions::filming::frame_timers::{expect_frames, time_frames};
use crate::actions::filming::frames::read_frames;
use crate::actions::filming::open_camera::saved_json;
use crate::actions::filming::running::Running;
use crate::actions::filming::sensors::Sensors;
use crate::actions::filming::start_encoder::start_encoder;
use crate::actions::filming::state::{Filming, Shared};
use crate::actions::filming::status::Status;
use crate::actions::filming::uploader::uploader;
use crate::actions::filming::web_out::{OPEN_KEY, WebOut, writer};
use crate::adapters::camera::detector_canvas::DetectorCanvas;
use crate::adapters::camera::lock::{Release, camera_lock};
use crate::adapters::camera::stream::Stream;
use crate::adapters::clock::mono;
use crate::adapters::device_key::device_key;
use crate::adapters::js::spawn;
use crate::adapters::outbox::waiting::Outbox;
use crate::adapters::screen_on::ScreenOn;
use crate::adapters::speaker::Speaker;
use crate::adapters::storage::ask_to_last;
use crate::adapters::video_element::VideoElement;
use crate::models::failure::Failure;
use crate::models::filming::Why;
use crate::models::res::Res;
use domain::{CameraSettings, Recording};
use futures::channel::mpsc::unbounded;
use leptos::prelude::*;
use recorder::Rec;
use std::cell::RefCell;
use std::rc::Rc;

/// Start recording `stream` (from [`open_camera`]) on `video`. The camera's id comes from this
/// browser's camera key. The recording owns the stream: stopping it closes the stream.
pub async fn start_filming(
    home_id: String,
    name: String,
    video: VideoElement,
    stream: Stream,
    status: Status,
    fresh: bool,
) -> Res<Running> {
    let release = camera_lock().await?.ok_or(Failure::OtherTab)?;
    // let go of the lock if anything below fails
    let mut guard = Release(Some(release.clone()));
    let key = device_key().await?;
    let settings: CameraSettings = saved_json("hc_settings").unwrap_or_default();
    status.between.set(settings.between);
    let camera = key.id.clone();
    let track = stream.play_in(&video).await?;
    // keep recordings when the browser runs low on space, and the screen on
    ask_to_last().await?;
    let mut screen = ScreenOn::keep();

    let outbox = Outbox::open(&home_id, &camera).await?;
    let (jobs, rx) = unbounded();
    spawn(writer(outbox.clone(), rx, status));
    let mut rec = Rec::new(&home_id, &camera, settings, WebOut { jobs, link: None });
    rec.recover(saved_json::<Recording>(OPEN_KEY));
    let me: Shared = Rc::new(RefCell::new(Filming {
        encoding: rec.encode,
        rec,
        video: video.clone(),
        t0: mono(),
        next_frame: 0.0,
        last_frame: mono(),
        frames: 0,
        enc: None,
        stopped: false,
        status,
    }));
    start_encoder(&me);

    let ctx = DetectorCanvas::new()?;
    let processor = read_frames(&me, &track, ctx.clone());
    let tick = (!processor).then(|| time_frames(&me, &video, ctx, settings.fps));
    // a camera that goes away (unplugged, taken by another app) stops the page, loudly
    let m = me.clone();
    let on_ended = track.when_ended(move || m.borrow_mut().fail(Why::Gone));
    let watchdog = expect_frames(&me, processor);
    screen.again_when_seen();
    let sensors = Sensors::start(&me);
    spawn(uploader(me.clone(), outbox, name, key, Speaker::new(), fresh));
    guard.0 = None;
    Ok(Running {
        _tick: tick,
        _watchdog: watchdog,
        _sensors: sensors,
        stream,
        me,
        screen,
        _on_ended: on_ended,
        release,
    })
}
