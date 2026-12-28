//! As much XML and addresses as those answers need.

/// Host, port and path of an `http://` address.
pub(crate) fn url(u: &str) -> Option<(&str, u16, &str)> {
    let rest = u.strip_prefix("http://")?;
    let (hp, path) = rest.find('/').map_or((rest, "/"), |i| rest.split_at(i));
    let (h, p) = hp
        .rsplit_once(':')
        .and_then(|(h, p)| Some((h, p.parse().ok()?)))
        .unwrap_or((hp, 80));
    Some((h, p, path))
}

/// The elements of a name, whatever their prefix: each one's `token` and what's inside. (None of the
/// names asked for here holds another of the same name.)
pub(crate) fn tagged<'a>(xml: &'a str, name: &str) -> Vec<(String, &'a str)> {
    let mut out = vec![];
    let mut at = 0;
    while let Some(i) = xml[at..].find('<').map(|i| at + i) {
        let Some(end) = xml[i..].find('>').map(|n| i + n) else {
            break;
        };
        let tag = &xml[i + 1..end];
        at = end + 1;
        let full = tag.split([' ', '\t', '\r', '\n', '/']).next().unwrap_or("");
        if full.is_empty() || full.rsplit(':').next() != Some(name) || tag.ends_with('/') {
            continue;
        }
        let Some(close) = xml[at..].find(&format!("</{full}>")).map(|n| at + n) else {
            continue;
        };
        let token = tag
            .split_once("token=")
            .and_then(|(_, t)| t.get(1..)?.split(['"', '\'']).next())
            .unwrap_or("");
        out.push((unescape(token), &xml[at..close]));
        at = close;
    }
    out
}

pub(crate) fn inner<'a>(xml: &'a str, name: &str) -> Vec<&'a str> {
    tagged(xml, name).into_iter().map(|t| t.1).collect()
}

pub(crate) fn text(xml: &str, name: &str) -> Option<String> {
    inner(xml, name).first().map(|s| unescape(s.trim()))
}

pub(crate) fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#38;", "&")
        .replace("&amp;", "&")
}
