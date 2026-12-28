//! Which of a camera's settings to take.

use crate::adapters::onvif::xml::{inner, tagged, text};

/// One of a camera's settings (a profile): how it gives its pictures.
pub(crate) struct Profile {
    pub(crate) token: String,
    pub(crate) source: String,
    pub(crate) lines: i64,
    pub(crate) h264: bool,
}

/// Which of a camera's settings to take: for each picture it takes (a recorder has several), a large one
/// to keep and a small one to look at. The large one is the largest up to 1080 lines, else the smallest;
/// but H.264 of a good size before another kind, since that can be kept as it is.
pub(crate) fn best(profiles: &str) -> Vec<(String, Option<String>)> {
    let mut by_source: Vec<Vec<Profile>> = vec![];
    for (token, p) in tagged(profiles, "Profiles") {
        let encoder = inner(p, "VideoEncoderConfiguration").into_iter().next().unwrap_or("");
        let p = Profile {
            token,
            source: text(p, "SourceToken").unwrap_or_default(),
            lines: text(encoder, "Height").and_then(|h| h.parse().ok()).unwrap_or(0),
            h264: text(encoder, "Encoding").is_none_or(|e| e.eq_ignore_ascii_case("h264")),
        };
        match by_source.iter_mut().find(|s| s[0].source == p.source) {
            Some(s) => s.push(p),
            None => by_source.push(vec![p]),
        }
    }
    let worth = |p: &Profile| {
        (
            p.h264 && (720..=1440).contains(&p.lines),
            if p.lines <= 1080 { p.lines } else { -p.lines },
        )
    };
    by_source
        .into_iter()
        .filter_map(|all| {
            let large = all.iter().max_by_key(|p| worth(p))?;
            // the smallest that still shows a cat across the room
            let small = all
                .iter()
                .filter(|p| (180..large.lines).contains(&p.lines))
                .min_by_key(|p| p.lines);
            Some((large.token.clone(), small.map(|p| p.token.clone())))
        })
        .collect()
}
