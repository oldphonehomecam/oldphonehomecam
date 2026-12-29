//! Starts the video encoder.

use crate::actions::filming::state::{Enc, Shared};
use crate::adapters::camera::encoder::Encoder;
use crate::adapters::codecs::{best, target_size};
use crate::adapters::js::spawn;
use crate::adapters::video_element::video_size;
use crate::models::failure::Failure;
use crate::models::filming::Why;

/// (Re)start the encoder for the current settings: H.264, which every viewer plays; VP9 on a device
/// that makes no H.264.
pub(crate) fn start_encoder(me: &Shared) {
    let me = me.clone();
    spawn(async move {
        let (max_h, fps, video) = {
            let mut st = me.borrow_mut();
            // noted now: frames that come while the browser answers don't start it again
            st.encoding = st.rec.encode;
            let (h, fps) = st.encoding;
            (h, fps.clamp(1, 30), st.video.clone())
        };
        let (vw, vh) = video_size(&video);
        let (w, h) = target_size(vw, vh, max_h);
        let mut cfg = best("avc1", w, h, fps).await;
        if cfg.is_none() {
            cfg = best("vp09", w, h, fps).await;
        }
        let Some(cfg) = cfg else {
            return me
                .borrow_mut()
                .fail(Why::Encoder(Failure::NoEncoder { width: w, height: h }));
        };
        let codec = cfg.codec();
        let (on_chunk, on_error) = (me.clone(), me.clone());
        let enc = match Encoder::start(
            &cfg,
            move |chunk| on_chunk.borrow_mut().chunk(chunk),
            move |e| on_error.borrow_mut().fail(Why::Encoder(e)),
        ) {
            Ok(e) => e,
            Err(e) => return me.borrow_mut().fail(Why::Encoder(e)),
        };
        let mut st = me.borrow_mut();
        if st.stopped {
            enc.close();
            return;
        }
        if let Some(old) = st.enc.take() {
            old.encoder.close();
        }
        st.rec.new_encoder();
        st.frames = 0;
        st.enc = Some(Enc {
            encoder: enc,
            codec,
            width: w,
            height: h,
        });
    });
}
