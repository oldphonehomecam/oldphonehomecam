//! A video track: its codec, its size, its clock.

pub const TIMESCALE: u32 = 1_000_000;

/// The track's codec and its configuration record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Codec {
    /// H.264; `avcc` is the `AVCDecoderConfigurationRecord` (`WebCodecs` `decoderConfig.description`
    /// with `avc: { format: "avc" }`)
    Avc { avcc: Vec<u8> },
    /// VP9; `codec` is the `WebCodecs` string, e.g. `vp09.00.40.08`
    Vp9 { codec: String },
    /// AV1; `codec` is the `WebCodecs` string, e.g. `av01.0.08M.08`; `av1c` the description if any
    Av1 { codec: String, av1c: Option<Vec<u8>> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Track {
    pub codec: Codec,
    pub width: u16,
    pub height: u16,
}

impl Track {
    /// The RFC 6381 / `WebCodecs` codec string (what `MediaSource.isTypeSupported` wants).
    pub fn codec_string(&self) -> String {
        match &self.codec {
            Codec::Avc { avcc } if avcc.len() >= 4 => format!("avc1.{:02x}{:02x}{:02x}", avcc[1], avcc[2], avcc[3]),
            Codec::Avc { .. } => "avc1.640028".into(),
            Codec::Vp9 { codec } | Codec::Av1 { codec, .. } => codec.clone(),
        }
    }
}
