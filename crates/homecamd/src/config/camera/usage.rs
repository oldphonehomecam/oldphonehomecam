//! How the camera program is used.

pub(crate) const CAMERA_USAGE: &str = "usage:
  homecamd camera        records and sends to the home's computer. Environment: COMPUTER_URL
                         (http://host:port), CAMERA_NAME, INPUT_DEV (/dev/video0, a webcam's name on
                         Windows, or rpicam: a Raspberry Pi's own camera) and SIZE (1920x1080), or INPUT_ARGS
                         (ffmpeg's input arguments, with SIZE); ENCODER=software (never the
                         graphics chip's encoder); ENCODER_PRESET=superfast|ultrafast|veryfast;
                         or WIFI_CAMERA (a file with a camera on the network, as the computer writes it);
                         SPEAKER=off (the owner can't talk through it);
                         CAMERA_DIR (key and outbox; default ~/.local/share/homecam/camera)
  homecamd camera id     prints this camera's id (to approve it on the watch page)";
