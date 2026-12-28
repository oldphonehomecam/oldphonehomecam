//! Starts the video encoder.

use crate::actions::filming::state::{Enc, Shared};
use crate::adapters::codecs::{best, target_size};
use crate::adapters::js::msg;
use crate::locales::fill;
use crate::models::filming::Why;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::VideoEncoder;

/// (Re)start the encoder for the current settings: H.264, which every viewer plays; VP9 on a device
/// that makes no H.264.
pub(crate) fn start_encoder(me: &Shared) {
    let me = me.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let (max_h, fps, video) = {
            let mut st = me.borrow_mut();
            // noted now: frames that come while the browser answers don't start it again
            st.encoding = st.rec.encode;
            let (h, fps) = st.encoding;
            (h, fps.clamp(1, 30), st.video.clone())
        };
        let (w, h) = target_size(video.video_width(), video.video_height(), max_h);
        let mut cfg = best("avc1", w, h, fps).await;
        if cfg.is_none() {
            cfg = best("vp09", w, h, fps).await;
        }
        let Some(cfg) = cfg else {
            return me.borrow_mut().fail(Why::Encoder(fill(
                crate::locales::w().camera.resolution_error,
                &[("w", &w), ("h", &h)],
            )));
        };
        let codec = cfg.get_codec();
        let m = me.clone();
        let on_out = Closure::<dyn FnMut(JsValue, JsValue)>::new(move |chunk: JsValue, meta: JsValue| {
            m.borrow_mut().chunk(chunk.unchecked_into(), meta);
        });
        let m = me.clone();
        let on_err = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| m.borrow_mut().fail(Why::Encoder(msg(e))));
        let init = web_sys::VideoEncoderInit::new(on_err.as_ref().unchecked_ref(), on_out.as_ref().unchecked_ref());
        let enc = match VideoEncoder::new(&init) {
            Ok(e) => e,
            Err(e) => return me.borrow_mut().fail(Why::Encoder(msg(e))),
        };
        if let Err(e) = enc.configure(&cfg) {
            return me.borrow_mut().fail(Why::Encoder(format!("{w}×{h}: {}", msg(e))));
        }
        let mut st = me.borrow_mut();
        if st.stopped {
            let _ = enc.close();
            return;
        }
        if let Some(old) = st.enc.take() {
            let _ = old.encoder.close();
        }
        st.rec.new_encoder();
        st.frames = 0;
        st.enc = Some(Enc {
            encoder: enc,
            codec,
            width: w,
            height: h,
            _cbs: (on_out, on_err),
        });
    });
}
