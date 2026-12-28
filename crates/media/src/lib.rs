//! Fragmented MP4 (CMAF-style), one video track.
//!
//! - [`init_segment`] + [`fragment`] write what a browser camera's `WebCodecs` encoder produces,
//!   one fragment per group of pictures (a keyframe every 2 s), so each fragment is a piece.
//! - [`split`] cuts an existing fragmented MP4 (e.g. an ffmpeg video of the kitchen recording)
//!   into its init segment and fragments, with their times.
//!
//! An init segment followed by any run of its fragments, in order, is a playable file and can be
//! fed to Media Source Extensions as is. Times use a 1 µs timescale, like `WebCodecs`.
//!
//! [`describe`] writes when and where a video was filmed into a file someone saves.

mod about;

pub use about::{describe, About};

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

/// One encoded frame.
#[derive(Clone, Copy, Debug)]
pub struct Sample<'a> {
    /// for H.264: length-prefixed NAL units (AVC format), see [`annexb_to_avc`]
    pub data: &'a [u8],
    /// decode time, µs (`WebCodecs` `timestamp`; no B-frames, so decode order = presentation order)
    pub time: i64,
    /// µs
    pub duration: u32,
    pub key: bool,
}

// ---------------------------------------------------------------------------------------------
// writing

struct W(Vec<u8>);

impl W {
    fn new() -> Self {
        Self(Vec::with_capacity(1024))
    }
    fn u8(&mut self, v: u8) -> &mut Self {
        self.0.push(v);
        self
    }
    fn u16(&mut self, v: u16) -> &mut Self {
        self.0.extend_from_slice(&v.to_be_bytes());
        self
    }
    fn u32(&mut self, v: u32) -> &mut Self {
        self.0.extend_from_slice(&v.to_be_bytes());
        self
    }
    fn u64(&mut self, v: u64) -> &mut Self {
        self.0.extend_from_slice(&v.to_be_bytes());
        self
    }
    fn bytes(&mut self, b: &[u8]) -> &mut Self {
        self.0.extend_from_slice(b);
        self
    }
    fn zeros(&mut self, n: usize) -> &mut Self {
        self.0.resize(self.0.len() + n, 0);
        self
    }
    /// a box: size, type, then whatever `body` writes
    fn boxed(&mut self, kind: [u8; 4], body: impl FnOnce(&mut Self)) -> &mut Self {
        let at = self.0.len();
        self.u32(0).bytes(&kind);
        body(self);
        let size = (self.0.len() - at) as u32;
        self.0[at..at + 4].copy_from_slice(&size.to_be_bytes());
        self
    }
    /// a full box: as `boxed`, with version and flags first
    fn full(&mut self, kind: [u8; 4], version: u8, flags: u32, body: impl FnOnce(&mut Self)) -> &mut Self {
        self.boxed(kind, |w| {
            w.u32(u32::from(version) << 24 | (flags & 0xff_ffff));
            body(w);
        })
    }
    fn matrix(&mut self) -> &mut Self {
        for v in [0x0001_0000u32, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000] {
            self.u32(v);
        }
        self
    }
}

/// `ftyp` + `moov` for one video track, no samples (they all live in fragments).
pub fn init_segment(t: &Track) -> Vec<u8> {
    let mut w = W::new();
    w.boxed(*b"ftyp", |w| {
        w.bytes(b"isom").u32(0x200).bytes(b"isomiso6mp41");
        if matches!(t.codec, Codec::Av1 { .. }) {
            w.bytes(b"av01");
        }
    });
    w.boxed(*b"moov", |w| {
        w.full(*b"mvhd", 0, 0, |w| {
            w.u32(0).u32(0).u32(1000).u32(0).u32(0x0001_0000).u16(0x0100).zeros(10).matrix().zeros(24).u32(2);
        });
        w.boxed(*b"trak", |w| {
            w.full(*b"tkhd", 0, 3, |w| {
                w.u32(0).u32(0).u32(1).u32(0).u32(0).zeros(8).u16(0).u16(0).u16(0).u16(0).matrix();
                w.u32(u32::from(t.width) << 16).u32(u32::from(t.height) << 16);
            });
            w.boxed(*b"mdia", |w| {
                w.full(*b"mdhd", 0, 0, |w| {
                    w.u32(0).u32(0).u32(TIMESCALE).u32(0).u16(0x55c4).u16(0);
                });
                w.full(*b"hdlr", 0, 0, |w| {
                    w.u32(0).bytes(b"vide").zeros(12).bytes(b"homecam\0");
                });
                w.boxed(*b"minf", |w| {
                    w.full(*b"vmhd", 0, 1, |w| {
                        w.zeros(8);
                    });
                    w.boxed(*b"dinf", |w| {
                        w.full(*b"dref", 0, 0, |w| {
                            w.u32(1).full(*b"url ", 0, 1, |_| {});
                        });
                    });
                    w.boxed(*b"stbl", |w| {
                        w.full(*b"stsd", 0, 0, |w| {
                            w.u32(1);
                            sample_entry(w, t);
                        });
                        w.full(*b"stts", 0, 0, |w| {
                            w.u32(0);
                        });
                        w.full(*b"stsc", 0, 0, |w| {
                            w.u32(0);
                        });
                        w.full(*b"stsz", 0, 0, |w| {
                            w.u32(0).u32(0);
                        });
                        w.full(*b"stco", 0, 0, |w| {
                            w.u32(0);
                        });
                    });
                });
            });
        });
        w.boxed(*b"mvex", |w| {
            w.full(*b"trex", 0, 0, |w| {
                w.u32(1).u32(1).u32(0).u32(0).u32(0);
            });
        });
    });
    w.0
}

fn sample_entry(w: &mut W, t: &Track) {
    let kind = match t.codec {
        Codec::Avc { .. } => b"avc1",
        Codec::Vp9 { .. } => b"vp09",
        Codec::Av1 { .. } => b"av01",
    };
    w.boxed(*kind, |w| {
        w.zeros(6).u16(1).zeros(16).u16(t.width).u16(t.height).u32(0x0048_0000).u32(0x0048_0000).u32(0).u16(1);
        let mut name = [0u8; 32];
        name[0] = 7;
        name[1..8].copy_from_slice(b"homecam");
        w.bytes(&name).u16(0x18).u16(0xffff);
        match &t.codec {
            Codec::Avc { avcc } => {
                w.boxed(*b"avcC", |w| {
                    w.bytes(avcc);
                });
            }
            Codec::Vp9 { codec } => {
                // vp09.PP.LL.DD: profile, level, bit depth; 4:2:0, BT.709, limited range
                let p: Vec<u8> = codec.split('.').skip(1).filter_map(|x| x.parse().ok()).collect();
                let (profile, level, depth) = (*p.first().unwrap_or(&0), *p.get(1).unwrap_or(&40), *p.get(2).unwrap_or(&8));
                w.full(*b"vpcC", 1, 0, |w| {
                    w.u8(profile).u8(level).u8(depth << 4 | 1 << 1).u8(1).u8(1).u8(1).u16(0);
                });
            }
            Codec::Av1 { codec, av1c } => {
                w.boxed(*b"av1C", |w| {
                    if let Some(c) = av1c {
                        w.bytes(c);
                    } else {
                        // av01.P.LLT.DD
                        let f: Vec<&str> = codec.split('.').collect();
                        let profile: u8 = f.get(1).and_then(|x| x.parse().ok()).unwrap_or(0);
                        let lt = f.get(2).copied().unwrap_or("08M");
                        let level: u8 = lt.get(..2).and_then(|x| x.parse().ok()).unwrap_or(8);
                        let tier = u8::from(lt.ends_with('H'));
                        let depth: u8 = f.get(3).and_then(|x| x.parse().ok()).unwrap_or(8);
                        let high = u8::from(depth > 8);
                        w.u8(0x81).u8(profile << 5 | level).u8(tier << 7 | high << 6 | 0b0000_1100).u8(0);
                    }
                });
            }
        }
    });
}

/// `moof` + `mdat` holding `samples` (in decode order, starting with a keyframe for a piece).
pub fn fragment(sequence: u32, samples: &[Sample<'_>]) -> Vec<u8> {
    let base = samples.first().map_or(0, |s| s.time.max(0) as u64);
    let mut w = W::new();
    let mut offset_at = 0;
    w.boxed(*b"moof", |w| {
        w.full(*b"mfhd", 0, 0, |w| {
            w.u32(sequence);
        });
        w.boxed(*b"traf", |w| {
            w.full(*b"tfhd", 0, 0x02_0000, |w| {
                w.u32(1);
            });
            w.full(*b"tfdt", 1, 0, |w| {
                w.u64(base);
            });
            // data offset, sample duration, size and flags present
            w.full(*b"trun", 0, 0x0001 | 0x0100 | 0x0200 | 0x0400, |w| {
                w.u32(samples.len() as u32);
                offset_at = w.0.len();
                w.u32(0);
                for s in samples {
                    let flags = if s.key { 0x0200_0000 } else { 0x0101_0000 };
                    w.u32(s.duration).u32(s.data.len() as u32).u32(flags);
                }
            });
        });
    });
    let data_offset = (w.0.len() + 8) as u32;
    w.0[offset_at..offset_at + 4].copy_from_slice(&data_offset.to_be_bytes());
    let total: usize = samples.iter().map(|s| s.data.len()).sum();
    w.u32((total + 8) as u32).bytes(b"mdat");
    for s in samples {
        w.bytes(s.data);
    }
    w.0
}

/// The same init segment with `tag` stored in a `udta` box at the end of `moov`.
///
/// Pieces are named by their hash, and two videos from the same encoder settings have
/// byte-identical init segments; tagging each with its recording keeps them separate pieces.
/// Players ignore `udta` contents.
pub fn tag_init(init: &[u8], tag: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(init.len() + tag.len() + 16);
    for (kind, whole, _) in boxes(init) {
        if &kind == b"moov" {
            let mut w = W::new();
            w.boxed(*b"udta", |w| {
                w.boxed(*b"hcam", |w| {
                    w.bytes(tag.as_bytes());
                });
            });
            let size = (whole.len() + w.0.len()) as u32;
            out.extend_from_slice(&size.to_be_bytes());
            out.extend_from_slice(&whole[4..]);
            out.extend_from_slice(&w.0);
        } else {
            out.extend_from_slice(whole);
        }
    }
    out
}

/// Annex B (start codes) to AVC (4-byte lengths), for encoders that only give Annex B.
pub fn annexb_to_avc(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + 16);
    for nal in annexb_nals(data) {
        out.extend_from_slice(&(nal.len() as u32).to_be_bytes());
        out.extend_from_slice(nal);
    }
    out
}

fn annexb_nals(data: &[u8]) -> Vec<&[u8]> {
    let mut starts = vec![];
    let mut i = 0;
    while i + 3 <= data.len() {
        if data[i] == 0 && data[i + 1] == 0 && data[i + 2] == 1 {
            starts.push(i + 3);
            i += 3;
        } else {
            i += 1;
        }
    }
    let mut nals = vec![];
    for (k, &s) in starts.iter().enumerate() {
        let mut e = starts.get(k + 1).map_or(data.len(), |&n| n - 3);
        while e > s && data[e - 1] == 0 {
            e -= 1; // trailing zero of a 4-byte start code
        }
        if e > s {
            nals.push(&data[s..e]);
        }
    }
    nals
}

// ---------------------------------------------------------------------------------------------
// reading

/// A fragment found by [`split`]: its bytes, time and duration in µs, and whether it starts with
/// a keyframe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fragment {
    pub bytes: Vec<u8>,
    pub start: i64,
    pub duration: i64,
    pub key: bool,
    pub samples: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Split {
    pub init: Vec<u8>,
    pub track: Option<Track>,
    pub fragments: Vec<Fragment>,
    /// the track's ticks per second (fragment times above are already in µs)
    pub timescale: u32,
}

/// `frag` (a `moof` and its `mdat`) with its decode times (`tfdt`) moved `add` ticks later:
/// joins fragments from files whose timelines each start at zero into one timeline.
pub fn rebase(frag: &[u8], add: u64) -> Vec<u8> {
    let mut out = frag.to_vec();
    let base = frag.as_ptr() as usize;
    let mut at = vec![];
    for (k, _, body) in boxes(frag) {
        if &k != b"moof" {
            continue;
        }
        for (k, _, traf) in boxes(body) {
            if &k != b"traf" {
                continue;
            }
            for (k, _, tfdt) in boxes(traf) {
                if &k == b"tfdt" && !tfdt.is_empty() {
                    at.push((tfdt.as_ptr() as usize - base, tfdt[0]));
                }
            }
        }
    }
    for (o, version) in at {
        if version == 1 {
            let v = u64::from_be_bytes(out[o + 4..o + 12].try_into().expect("tfdt v1 has 8 bytes")).wrapping_add(add);
            out[o + 4..o + 12].copy_from_slice(&v.to_be_bytes());
        } else {
            let v = u64::from(u32::from_be_bytes(out[o + 4..o + 8].try_into().expect("tfdt v0 has 4 bytes"))).wrapping_add(add) as u32;
            out[o + 4..o + 8].copy_from_slice(&v.to_be_bytes());
        }
    }
    out
}

/// The first decode time (`tfdt`, in ticks) of a fragment.
fn first_tfdt(frag: &[u8]) -> Option<u64> {
    for (k, _, body) in boxes(frag) {
        if &k != b"moof" {
            continue;
        }
        for (_, _, traf) in boxes(body).filter(|b| &b.0 == b"traf") {
            for (k, _, t) in boxes(traf) {
                if &k == b"tfdt" && t.len() >= 8 {
                    return Some(if t[0] == 1 { u64::from_be_bytes(t.get(4..12)?.try_into().ok()?) } else { u64::from(u32::from_be_bytes(t[4..8].try_into().ok()?)) });
                }
            }
        }
    }
    None
}

/// A fragmented MP4 whose times start at zero: a video cut from the middle of a recording plays
/// from 0:00 in any player, not from where it sat in that recording.
pub fn from_zero(mp4: &[u8]) -> Result<Vec<u8>, String> {
    let s = split(mp4)?;
    let first = s.fragments.first().and_then(|f| first_tfdt(&f.bytes)).unwrap_or(0);
    let mut out = s.init;
    for f in &s.fragments {
        out.extend(rebase(&f.bytes, 0u64.wrapping_sub(first)));
    }
    Ok(out)
}

/// Iterate the boxes in `b`: (type, whole box, body).
fn boxes(b: &[u8]) -> impl Iterator<Item = ([u8; 4], &[u8], &[u8])> {
    let mut at = 0usize;
    std::iter::from_fn(move || {
        if at + 8 > b.len() {
            return None;
        }
        let mut size = u32::from_be_bytes(b[at..at + 4].try_into().ok()?) as usize;
        let kind: [u8; 4] = b[at + 4..at + 8].try_into().ok()?;
        let mut head = 8;
        if size == 1 {
            size = u64::from_be_bytes(b.get(at + 8..at + 16)?.try_into().ok()?) as usize;
            head = 16;
        } else if size == 0 {
            size = b.len() - at;
        }
        if size < head || at + size > b.len() {
            return None;
        }
        let whole = &b[at..at + size];
        at += size;
        Some((kind, whole, &whole[head..]))
    })
}

fn child(b: &[u8], kind: [u8; 4]) -> Option<&[u8]> {
    boxes(b).find(|(k, ..)| *k == kind).map(|(_, _, body)| body)
}

fn be32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}
fn be64(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_be_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

/// Ticks per second in an `mvhd` or `mdhd`.
fn timescale(header: &[u8]) -> Option<u32> {
    be32(header, if header.first() == Some(&1) { 20 } else { 12 })
}

struct TrakInfo {
    timescale: u32,
    default_duration: u32,
    track: Option<Track>,
}

fn read_moov(moov: &[u8]) -> Option<TrakInfo> {
    let trak = child(moov, *b"trak")?;
    let mdia = child(trak, *b"mdia")?;
    let mdhd = child(mdia, *b"mdhd")?;
    let timescale = timescale(mdhd)?;
    let default_duration = child(moov, *b"mvex").and_then(|m| child(m, *b"trex")).and_then(|t| be32(t, 12)).unwrap_or(0);
    let stsd = child(mdia, *b"minf").and_then(|m| child(m, *b"stbl")).and_then(|s| child(s, *b"stsd"));
    let track = stsd.and_then(|s| {
        let (kind, _, entry) = boxes(s.get(8..)?).next()?;
        let (width, height) = (u16::from_be_bytes(entry.get(24..26)?.try_into().ok()?), u16::from_be_bytes(entry.get(26..28)?.try_into().ok()?));
        let config = entry.get(78..)?;
        let codec = match &kind {
            b"avc1" | b"avc3" => Codec::Avc { avcc: child(config, *b"avcC")?.to_vec() },
            b"vp09" => {
                let c = child(config, *b"vpcC")?;
                Codec::Vp9 { codec: format!("vp09.{:02}.{:02}.{:02}", c.get(4)?, c.get(5)?, c.get(6)? >> 4) }
            }
            b"av01" => {
                let c = child(config, *b"av1C")?;
                let (profile, level, tier) = (c.get(1)? >> 5, c.get(1)? & 0x1f, c.get(2)? >> 7);
                let depth = if c.get(2)? & 0x40 != 0 {
                    if c.get(2)? & 0x20 != 0 {
                        12
                    } else {
                        10
                    }
                } else {
                    8
                };
                Codec::Av1 { codec: format!("av01.{profile}.{level:02}{}.{depth:02}", if tier == 1 { 'H' } else { 'M' }), av1c: Some(c.to_vec()) }
            }
            _ => return None,
        };
        Some(Track { codec, width, height })
    });
    Some(TrakInfo { timescale, default_duration, track })
}

/// (base decode time, total duration, sample count, first sample is a keyframe), in track units.
fn read_moof(moof: &[u8], default_duration: u32) -> Option<(u64, u64, u32, bool)> {
    let traf = child(moof, *b"traf")?;
    let tfhd = child(traf, *b"tfhd")?;
    let tf_flags = be32(tfhd, 0)? & 0xff_ffff;
    let mut at = 8; // version/flags + track id
    if tf_flags & 0x01 != 0 {
        at += 8;
    }
    if tf_flags & 0x02 != 0 {
        at += 4;
    }
    let tf_duration = if tf_flags & 0x08 != 0 { be32(tfhd, at)? } else { default_duration };
    if tf_flags & 0x08 != 0 {
        at += 4;
    }
    if tf_flags & 0x10 != 0 {
        at += 4;
    }
    let tf_sample_flags = if tf_flags & 0x20 != 0 { be32(tfhd, at) } else { None };
    let base = child(traf, *b"tfdt").and_then(|t| if t[0] == 1 { be64(t, 4) } else { be32(t, 4).map(u64::from) }).unwrap_or(0);
    let (mut total, mut count, mut key) = (0u64, 0u32, true);
    for (k, _, trun) in boxes(traf) {
        if &k != b"trun" {
            continue;
        }
        let flags = be32(trun, 0)? & 0xff_ffff;
        let n = be32(trun, 4)?;
        let mut at = 8;
        if flags & 0x001 != 0 {
            at += 4;
        }
        let first_flags = if flags & 0x004 != 0 {
            at += 4;
            be32(trun, at - 4)
        } else {
            None
        };
        for i in 0..n {
            let mut d = tf_duration;
            if flags & 0x100 != 0 {
                d = be32(trun, at)?;
                at += 4;
            }
            if flags & 0x200 != 0 {
                at += 4;
            }
            let mut sf = tf_sample_flags;
            if flags & 0x400 != 0 {
                sf = be32(trun, at);
                at += 4;
            }
            if flags & 0x800 != 0 {
                at += 4;
            }
            if i == 0 && count == 0 {
                let f = first_flags.or(sf);
                key = f.is_none_or(|f| f & 0x0001_0000 == 0);
            }
            total += u64::from(d);
        }
        count += n;
    }
    Some((base, total, count, key))
}

/// Split a fragmented MP4 into its init segment and fragments (`moof` with its `mdat`, plus any
/// `styp`/`sidx`/`prft` right before it). Times are converted to µs.
pub fn split(mp4: &[u8]) -> Result<Split, String> {
    let (mut init, mut info, mut fragments, mut pending) = (Vec::new(), None, Vec::new(), Vec::new());
    let mut cur: Option<(Vec<u8>, u64, u64, u32, bool)> = None;
    for (kind, whole, body) in boxes(mp4) {
        match &kind {
            b"ftyp" | b"moov" if fragments.is_empty() && cur.is_none() => {
                init.extend_from_slice(whole);
                if &kind == b"moov" {
                    info = read_moov(body);
                }
            }
            b"moof" => {
                let ti = info.as_ref().ok_or("moof before moov")?;
                let (base, dur, n, key) = read_moof(body, ti.default_duration).ok_or("unreadable moof")?;
                let mut bytes = std::mem::take(&mut pending);
                bytes.extend_from_slice(whole);
                cur = Some((bytes, base, dur, n, key));
            }
            b"mdat" => {
                let (mut bytes, base, dur, n, key) = cur.take().ok_or("mdat without moof")?;
                bytes.extend_from_slice(whole);
                let ts = info.as_ref().map_or_else(|| i64::from(TIMESCALE), |i| i64::from(i.timescale)).max(1);
                let us = |v: u64| (i128::from(v) * 1_000_000 / i128::from(ts)) as i64;
                fragments.push(Fragment { bytes, start: us(base), duration: us(dur), key, samples: n });
            }
            b"styp" | b"sidx" | b"prft" => pending.extend_from_slice(whole),
            _ => {}
        }
    }
    if init.is_empty() {
        return Err("no init segment (ftyp/moov)".into());
    }
    // ffmpeg's last fragment may lack durations; use the gap to the next where it's missing
    for i in 0..fragments.len().saturating_sub(1) {
        if fragments[i].duration == 0 {
            fragments[i].duration = fragments[i + 1].start - fragments[i].start;
        }
    }
    let timescale = info.as_ref().map_or(TIMESCALE, |i| i.timescale);
    Ok(Split { init, track: info.and_then(|i| i.track), fragments, timescale })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn avcc() -> Vec<u8> {
        // High profile, level 4.0, one tiny SPS and PPS (not decodable; enough for the boxes)
        vec![1, 0x64, 0x00, 0x28, 0xff, 0xe1, 0, 4, 0x67, 0x64, 0, 0x28, 1, 0, 2, 0x68, 0xee]
    }

    #[test]
    fn a_video_from_the_middle_starts_at_zero() {
        let t = Track { codec: Codec::Avc { avcc: avcc() }, width: 1280, height: 720 };
        let frame = vec![0, 0, 0, 2, 0x65, 0x88];
        let mut file = init_segment(&t);
        // two fragments 390 s into a recording
        for g in 0..2i64 {
            let samples: Vec<Sample<'_>> = (0..10).map(|i| Sample { data: &frame, time: 390_000_000 + (g * 10 + i) * 100_000, duration: 100_000, key: i == 0 }).collect();
            file.extend(fragment(g as u32 + 1, &samples));
        }
        assert_eq!(split(&file).unwrap().fragments[0].start, 390_000_000);
        let s = split(&from_zero(&file).unwrap()).unwrap();
        assert_eq!(s.fragments.iter().map(|f| f.start).collect::<Vec<_>>(), vec![0, 1_000_000]);
    }

    #[test]
    fn written_fragments_split_back_with_times() {
        let t = Track { codec: Codec::Avc { avcc: avcc() }, width: 1280, height: 720 };
        assert_eq!(t.codec_string(), "avc1.640028");
        let mut file = init_segment(&t);
        let frame = vec![0, 0, 0, 2, 0x65, 0x88];
        for g in 0..3 {
            let samples: Vec<Sample<'_>> = (0..30).map(|i| Sample { data: &frame, time: (g * 30 + i) * 66_667, duration: 66_667, key: i == 0 }).collect();
            file.extend(fragment(g as u32 + 1, &samples));
        }
        let s = split(&file).unwrap();
        assert_eq!(s.track, Some(t));
        assert_eq!(s.fragments.len(), 3);
        assert_eq!((s.fragments[1].start, s.fragments[1].duration, s.fragments[1].samples, s.fragments[1].key), (30 * 66_667, 30 * 66_667, 30, true));
        let mut again = s.init.clone();
        for f in &s.fragments {
            again.extend_from_slice(&f.bytes);
        }
        assert_eq!(again, file);
    }

    #[test]
    fn rebase_moves_fragments_later() {
        let t = Track { codec: Codec::Avc { avcc: avcc() }, width: 1280, height: 720 };
        let frame = vec![0, 0, 0, 2, 0x65, 0x88];
        let samples: Vec<Sample<'_>> = (0..30).map(|i| Sample { data: &frame, time: i * 66_667, duration: 66_667, key: i == 0 }).collect();
        let mut file = init_segment(&t);
        file.extend(rebase(&fragment(1, &samples), 600 * u64::from(TIMESCALE)));
        let s = split(&file).unwrap();
        assert_eq!(s.fragments[0].start, 600_000_000);
    }

    #[test]
    fn tagged_inits_differ_and_still_parse() {
        let t = Track { codec: Codec::Avc { avcc: avcc() }, width: 1280, height: 720 };
        let init = init_segment(&t);
        let (a, b) = (tag_init(&init, "p1"), tag_init(&init, "p2"));
        assert_ne!(a, b);
        assert_eq!(split(&a).unwrap().track, Some(t));
    }

    #[test]
    fn annexb_becomes_length_prefixed() {
        let b = [0, 0, 0, 1, 0x67, 1, 2, 0, 0, 1, 0x68, 3, 0, 0, 0, 1, 0x65, 9, 9];
        assert_eq!(annexb_to_avc(&b), vec![0, 0, 0, 3, 0x67, 1, 2, 0, 0, 0, 2, 0x68, 3, 0, 0, 0, 3, 0x65, 9, 9]);
    }

    #[test]
    fn av1_and_vp9_configs_round_trip_their_codec_strings() {
        for codec in [Codec::Vp9 { codec: "vp09.00.40.08".into() }, Codec::Av1 { codec: "av01.0.08M.08".into(), av1c: None }] {
            let t = Track { codec, width: 640, height: 360 };
            let s = split(&init_segment(&t)).unwrap();
            assert_eq!(s.track.unwrap().codec_string(), t.codec_string());
        }
    }
}
