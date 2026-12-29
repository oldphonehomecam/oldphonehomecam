//! What this browser can encode, and at what size.

use crate::adapters::js::wait_any;
use wasm_bindgen::JsCast;
use web_sys::{VideoEncoder, VideoEncoderConfig};

/// Codec strings by family, for the resolution, the best first. H.264 has several: some phones make
/// only the simpler ones (High, Main, Constrained Baseline, Baseline).
pub(crate) fn codecs_for(family: &str, height: u32) -> Vec<String> {
    match family {
        "av01" => vec!["av01.0.08M.08".into()],
        "vp09" => vec!["vp09.00.40.08".into()],
        _ => ["6400", "4d00", "42e0", "4200"]
            .map(|profile| format!("avc1.{profile}{}", if height > 720 { "28" } else { "1f" }))
            .to_vec(),
    }
}

/// How to set up the encoder: a codec, a size, a rate.
pub(crate) struct EncoderConfig(pub(crate) VideoEncoderConfig);

impl EncoderConfig {
    /// Its codec string, like `avc1.64001f`.
    pub(crate) fn codec(&self) -> String {
        self.0.get_codec()
    }
}

/// The best of a family that this browser encodes at this size.
pub(crate) async fn best(family: &str, w: u32, h: u32, fps: u32) -> Option<EncoderConfig> {
    for codec in codecs_for(family, h) {
        let c = encoder_config(&codec, w, h, fps);
        if supported(&c).await {
            return Some(EncoderConfig(c));
        }
    }
    None
}

pub(crate) fn encoder_config(codec: &str, w: u32, h: u32, fps: u32) -> VideoEncoderConfig {
    let c = VideoEncoderConfig::new(codec, h, w);
    let base = if h > 720 {
        4e6
    } else if h > 480 {
        2.5e6
    } else {
        1.2e6
    };
    // VP9 and AV1 reach the same quality with less
    c.set_bitrate(if codec.starts_with("avc1") { base } else { base * 0.6 } as u32);
    c.set_framerate(f64::from(fps));
    c.set_bitrate_mode(web_sys::VideoEncoderBitrateMode::Variable);
    c.set_latency_mode(web_sys::LatencyMode::Quality);
    // H.264 comes as AVC (length-prefixed, avcC in decoderConfig.description): WebCodecs' default
    c
}

pub(crate) async fn supported(c: &VideoEncoderConfig) -> bool {
    // the answer is a plain object: browsers have no `VideoEncoderSupport` class to check it against
    match wait_any(VideoEncoder::is_config_supported(c)).await {
        Ok(s) => s
            .unchecked_into::<web_sys::VideoEncoderSupport>()
            .get_supported()
            .unwrap_or(false),
        Err(_) => false,
    }
}

/// Codec families this browser encodes at this size: (width, height).
pub async fn encodable((w, h): (u32, u32)) -> Vec<String> {
    let mut out = vec![];
    for fam in ["avc1", "vp09", "av01"] {
        if best(fam, w, h, 15).await.is_some() {
            out.push(fam.to_string());
        }
    }
    out
}

/// The encoder size for this video under `max_height` (even numbers).
pub(crate) fn target_size(vw: u32, vh: u32, max_h: u32) -> (u32, u32) {
    let h = vh.min(max_h.max(240));
    let w = (f64::from(vw) * f64::from(h) / f64::from(vh.max(1))).round() as u32;
    (w & !1, h & !1)
}
