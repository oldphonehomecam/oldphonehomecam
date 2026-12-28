//! Starts the camera: the picture, the recording, the way to the home computer.

use crate::actions::filming::frame_timers::{detector_canvas, expect_frames, time_frames};
use crate::actions::filming::frames::read_frames;
use crate::actions::filming::one_camera::{Release, camera_lock};
use crate::actions::filming::open_camera::saved_json;
use crate::actions::filming::running::Running;
use crate::actions::filming::sensors::Sensors;
use crate::actions::filming::start_encoder::start_encoder;
use crate::actions::filming::start_error::StartError;
use crate::actions::filming::state::{Filming, Shared};
use crate::actions::filming::status::Status;
use crate::actions::filming::uploader::uploader;
use crate::actions::filming::web_out::{OPEN_KEY, WebOut, writer};
use crate::adapters::clock::{mono, sleep};
use crate::adapters::device_key::device_key;
use crate::adapters::js::{msg, wait_any};
use crate::adapters::outbox::waiting::Outbox;
use crate::adapters::page;
use crate::adapters::screen_on::{keep_screen_on, screen_on_again};
use crate::adapters::speaker::Speaker;
use crate::locales::w;
use crate::models::filming::Why;
use crate::models::res::Res;
use domain::{CameraSettings, Recording};
use futures::channel::mpsc::unbounded;
use leptos::prelude::*;
use recorder::Rec;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{HtmlVideoElement, MediaStreamTrack};

/// Start recording `stream` (from [`open_camera`]) on `video`. The camera's id comes from this
/// browser's camera key. The recording owns the stream: stopping it closes the stream.
pub async fn start_filming(
    home_id: String,
    name: String,
    video: HtmlVideoElement,
    stream: web_sys::MediaStream,
    status: Status,
    fresh: bool,
) -> Result<Running, StartError> {
    let release = camera_lock().await?.ok_or(StartError::OtherTab)?;
    // let go of the lock if anything below fails
    let mut guard = Release(Some(release.clone()));
    let key = device_key().await?;
    let settings: CameraSettings = saved_json("hc_settings").unwrap_or_default();
    status.between.set(settings.between);
    let camera = key.id.clone();
    let track = play_here(&video, &stream).await?;
    // keep recordings when the browser runs low on space, and the screen on
    let _ = wait_any(page::window().navigator().storage().persist().map_err(msg)?).await;
    let wake = Rc::new(RefCell::new(None));
    keep_screen_on(&wake);

    let outbox = Outbox::open(&home_id, &camera).await?;
    let (jobs, rx) = unbounded();
    wasm_bindgen_futures::spawn_local(writer(outbox.clone(), rx, status));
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

    let ctx = detector_canvas()?;
    let processor = read_frames(&me, &track, ctx.clone());
    let tick = (!processor).then(|| time_frames(&me, &video, ctx, settings.fps));
    // a camera that goes away (unplugged, taken by another app) stops the page, loudly
    let m = me.clone();
    let on_ended = Closure::<dyn FnMut()>::new(move || m.borrow_mut().fail(Why::Gone));
    track.set_onended(Some(on_ended.as_ref().unchecked_ref()));
    let watchdog = expect_frames(&me, processor);
    let on_visible = screen_on_again(&wake);
    let sensors = Sensors::start(&me);
    wasm_bindgen_futures::spawn_local(uploader(me.clone(), outbox, name, key, Speaker::new(), fresh));
    guard.0 = None;
    Ok(Running {
        _tick: tick,
        _watchdog: watchdog,
        _sensors: sensors,
        stream,
        me,
        wake,
        on_visible,
        _on_ended: on_ended,
        release,
    })
}

/// Show the camera's stream in the page's video, once it has a picture; its video track.
pub(crate) async fn play_here(video: &HtmlVideoElement, stream: &web_sys::MediaStream) -> Res<MediaStreamTrack> {
    let track: MediaStreamTrack = stream
        .get_video_tracks()
        .get(0)
        .dyn_into()
        .map_err(|_| w().camera.stopped_no_video.to_string())?;
    video.set_src_object(Some(stream));
    video.set_muted(true);
    let _ = wait_any(video.play().map_err(msg)?).await;
    for _ in 0..50 {
        if video.video_width() > 0 {
            break;
        }
        sleep(100).await;
    }
    Ok(track)
}
