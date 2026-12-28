//! An H.264 encoder's setup, as MP4 wants it.

/// avcC from an H.264 encoder's codec config (SPS and PPS, Annex B).
pub fn avcc(config: &[u8]) -> Option<Vec<u8>> {
    let avc = media::annexb_to_avc(config);
    let (mut sps, mut pps) = (None, None);
    let mut i = 0;
    while i + 4 <= avc.len() {
        let n = u32::from_be_bytes(avc[i..i + 4].try_into().ok()?) as usize;
        let nal = avc.get(i + 4..i + 4 + n)?;
        match nal.first().map(|b| b & 0x1f) {
            Some(7) => sps = Some(nal),
            Some(8) => pps = Some(nal),
            _ => {}
        }
        i += 4 + n;
    }
    let (sps, pps) = (sps?, pps?);
    if sps.len() < 4 {
        return None;
    }
    let mut out = vec![1, sps[1], sps[2], sps[3], 0xff, 0xe1];
    out.extend_from_slice(&(sps.len() as u16).to_be_bytes());
    out.extend_from_slice(sps);
    out.push(1);
    out.extend_from_slice(&(pps.len() as u16).to_be_bytes());
    out.extend_from_slice(pps);
    Some(out)
}
