//! The Linux camera (`homecamd camera`): a webcam on any Linux machine, recording exactly like
//! the phones, through `recorder`, and connecting to its home computer like them.
//!
//! ffmpeg reads the camera and gives two streams: H.264 at the rate and size the recording asks
//! for (Annex B on stdout; a keyframe every 2 s), and a JPEG twice a second (through a FIFO),
//! which is both the detector's frame and the picture the recording asks for. Times come from
//! frame counts, on one clock that keeps running when ffmpeg is restarted (a new size or rate,
//! or ffmpeg dying).
//!
//! A Raspberry Pi's own camera isn't a device ffmpeg can read: `rpicam-vid` reads it and hands its
//! frames to ffmpeg.

pub mod command;
pub mod ffmpeg_args;
pub mod keep_recording;
pub mod kept;
pub mod listen;
pub mod made;
pub mod made_command;
pub mod notice;
pub mod open_stream;
pub mod read_kept;
pub mod read_made;
pub mod record;
pub mod running;
pub mod seen;
