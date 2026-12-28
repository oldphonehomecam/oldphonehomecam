//! Ready-made cameras on the network, by the standard most of them speak (ONVIF): which there are
//! (WS-Discovery, a question everyone on the network hears), and where a camera's video is (SOAP over
//! HTTP, with the login as a digest, never in the open).

use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use base64::prelude::{Engine, BASE64_STANDARD};
use domain::{WifiLogin, WifiTrouble};
use sha1::{Digest, Sha1};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpStream, UdpSocket};
use tokio::time::timeout;

use super::files::{esc, percent_decode};

/// Where cameras serve it when nothing says: most, Tapo, Reolink and others.
const PORTS: [u16; 5] = [80, 2020, 8000, 8080, 8899];
const SERVICE: &str = "/onvif/device_service";
const BIGGEST: u64 = 1 << 20;

/// A camera that answered: its address (with the port, when it isn't 80) and name.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Seen {
    pub(super) address: String,
    pub(super) name: String,
}

/// Ask everyone on the network of `lan`, and listen for 3 s.
pub(super) async fn find(lan: IpAddr) -> std::io::Result<Vec<Seen>> {
    let socket = UdpSocket::bind(SocketAddr::new(lan, 0)).await?;
    let id = uuid();
    let probe = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><e:Envelope xmlns:e="http://www.w3.org/2003/05/soap-envelope" xmlns:w="http://schemas.xmlsoap.org/ws/2004/08/addressing" xmlns:d="http://schemas.xmlsoap.org/ws/2005/04/discovery" xmlns:dn="http://www.onvif.org/ver10/network/wsdl"><e:Header><w:MessageID>uuid:{id}</w:MessageID><w:To>urn:schemas-xmlsoap-org:ws:2005:04:discovery</w:To><w:Action>http://schemas.xmlsoap.org/ws/2005/04/discovery/Probe</w:Action></e:Header><e:Body><d:Probe><d:Types>dn:NetworkVideoTransmitter</d:Types></d:Probe></e:Body></e:Envelope>"#
    );
    let mut found: Vec<Seen> = vec![];
    let mut buf = vec![0u8; 65536];
    // twice: Wi-Fi drops such packets easily
    for wait in [Duration::from_secs(1), Duration::from_secs(2)] {
        socket.send_to(probe.as_bytes(), "239.255.255.250:3702").await?;
        let _ = timeout(wait, async {
            while let Ok((n, from)) = socket.recv_from(&mut buf).await {
                let Some(seen) = answer(&String::from_utf8_lossy(&buf[..n]), from.ip()) else { continue };
                if !found.iter().any(|f| f.address == seen.address) {
                    found.push(seen);
                }
            }
        })
        .await;
    }
    Ok(found)
}

/// One camera's answer. It's at the address it answered from, whatever it believes.
fn answer(xml: &str, from: IpAddr) -> Option<Seen> {
    let at = text(xml, "XAddrs")?;
    let port = at.split_whitespace().find_map(|u| Some(url(u)?.1)).unwrap_or(80);
    let scope = |what: &str| {
        let scopes = text(xml, "Scopes")?;
        let v = scopes.split_whitespace().find_map(|s| s.strip_prefix("onvif://www.onvif.org/")?.strip_prefix(what)?.strip_prefix('/').map(String::from))?;
        Some(percent_decode(&v).unwrap_or(v))
    };
    let name = scope("name").or_else(|| scope("hardware")).unwrap_or_default();
    Some(Seen { address: if port == 80 { from.to_string() } else { format!("{from}:{port}") }, name: name.chars().take(60).collect() })
}

/// A camera's video: its address, and what it's called there.
#[derive(Debug, PartialEq, Eq, Clone)]
pub(super) struct Stream {
    pub(super) view: String,
    /// the same pictures, small
    pub(super) small: Option<String>,
    pub(super) name: String,
}

/// The videos of the camera at `host`: one per picture it takes, the best up to 1080 lines. `None`
/// when nothing there speaks ONVIF.
pub(super) async fn streams(host: &str, port: Option<u16>, login: &WifiLogin) -> Option<Result<Vec<Stream>, WifiTrouble>> {
    let one = port.map(|p| [p]);
    for &port in one.as_ref().map_or(&PORTS[..], |p| &p[..]) {
        // the time is told to everyone; a camera whose clock is wrong refuses a login made with ours
        let Some(when) = ask(host, port, SERVICE, None, r#"<GetSystemDateAndTime xmlns="http://www.onvif.org/ver10/device/wsdl"/>"#).await else { continue };
        let ahead = clock(&when).map_or(0, |t| t - jiff::Timestamp::now().as_second());
        return Some(videos(host, port, &Login { login, ahead }).await);
    }
    None
}

async fn videos(host: &str, port: u16, login: &Login<'_>) -> Result<Vec<Stream>, WifiTrouble> {
    let get = |path: String, body: String| async move {
        let r = ask(host, port, &path, Some(login), &body).await.ok_or(WifiTrouble::Away)?;
        if refused(&r) {
            return Err(WifiTrouble::Login);
        }
        Ok(r)
    };
    let caps = get(SERVICE.into(), r#"<GetCapabilities xmlns="http://www.onvif.org/ver10/device/wsdl"><Category>Media</Category></GetCapabilities>"#.into()).await?;
    let media = inner(&caps, "Media").into_iter().find_map(|m| text(m, "XAddr")).and_then(|u| Some(url(&u)?.2.to_string())).unwrap_or_else(|| "/onvif/Media".into());
    let profiles = get(media.clone(), r#"<GetProfiles xmlns="http://www.onvif.org/ver10/media/wsdl"/>"#.into()).await?;
    let video = async |token: &str| -> Result<Option<String>, WifiTrouble> {
        let body = format!(
            r#"<GetStreamUri xmlns="http://www.onvif.org/ver10/media/wsdl"><StreamSetup><Stream xmlns="http://www.onvif.org/ver10/schema">RTP-Unicast</Stream><Transport xmlns="http://www.onvif.org/ver10/schema"><Protocol>RTSP</Protocol></Transport></StreamSetup><ProfileToken>{}</ProfileToken></GetStreamUri>"#,
            esc(token)
        );
        let uri = text(&get(media.clone(), body).await?, "Uri");
        // the address it was reached at, not the one it believes it has; and no login in it
        Ok(uri.and_then(|u| stream_at(&u)).map(|(port, path)| format!("rtsp://{host}:{port}{path}")))
    };
    let mut out: Vec<Stream> = vec![];
    for (large, small) in best(&profiles) {
        let Some(view) = video(&large).await? else { continue };
        if out.iter().any(|s| s.view == view) {
            continue;
        }
        let small = match small {
            Some(token) => video(&token).await.ok().flatten().filter(|s| *s != view),
            None => None,
        };
        out.push(Stream { view, small, name: String::new() });
    }
    if out.len() > 1 {
        for (i, s) in out.iter_mut().enumerate() {
            s.name = format!("Camera {}", i + 1);
        }
    }
    Ok(out)
}

/// Port and path of a video's address (`rtsp://[login@]host[:port]/path`).
fn stream_at(uri: &str) -> Option<(u16, String)> {
    let rest = uri.trim().strip_prefix("rtsp://")?;
    let (hp, path) = rest.find('/').map_or((rest, ""), |i| rest.split_at(i));
    let hp = hp.rsplit('@').next()?;
    let port = hp.rsplit_once(':').and_then(|(_, p)| p.parse().ok()).unwrap_or(554);
    Some((port, path.to_string()))
}

/// One of a camera's settings (a profile): how it gives its pictures.
struct Profile {
    token: String,
    source: String,
    lines: i64,
    h264: bool,
}

/// Which of a camera's settings to take: for each picture it takes (a recorder has several), a large one
/// to keep and a small one to look at. The large one is the largest up to 1080 lines, else the smallest;
/// but H.264 of a good size before another kind, since that can be kept as it is.
fn best(profiles: &str) -> Vec<(String, Option<String>)> {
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
    let worth = |p: &Profile| (p.h264 && (720..=1440).contains(&p.lines), if p.lines <= 1080 { p.lines } else { -p.lines });
    by_source
        .into_iter()
        .filter_map(|all| {
            let large = all.iter().max_by_key(|p| worth(p))?;
            // the smallest that still shows a cat across the room
            let small = all.iter().filter(|p| (180..large.lines).contains(&p.lines)).min_by_key(|p| p.lines);
            Some((large.token.clone(), small.map(|p| p.token.clone())))
        })
        .collect()
}

struct Login<'a> {
    login: &'a WifiLogin,
    /// how far the camera's clock is ahead of ours, s
    ahead: i64,
}

impl Login<'_> {
    /// WS-Security's digest: the password itself never goes out.
    fn header(&self) -> String {
        if self.login.login_name.is_empty() {
            return String::new();
        }
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).expect("random bytes");
        let created = jiff::Timestamp::from_second(jiff::Timestamp::now().as_second() + self.ahead).unwrap_or_else(|_| jiff::Timestamp::now()).to_string();
        let digest = Sha1::new().chain_update(nonce).chain_update(&created).chain_update(&self.login.password).finalize();
        format!(
            r#"<s:Header><Security s:mustUnderstand="1" xmlns="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd"><UsernameToken><Username>{}</Username><Password Type="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-username-token-profile-1.0#PasswordDigest">{}</Password><Nonce EncodingType="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-soap-message-security-1.0#Base64Binary">{}</Nonce><Created xmlns="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd">{created}</Created></UsernameToken></Security></s:Header>"#,
            esc(&self.login.login_name),
            BASE64_STANDARD.encode(digest),
            BASE64_STANDARD.encode(nonce),
        )
    }
}

/// Post a question; the answer, when it's XML of this kind (also a refusal).
async fn ask(host: &str, port: u16, path: &str, login: Option<&Login<'_>>, body: &str) -> Option<String> {
    let header = login.map_or_default(Login::header);
    let xml = format!(r#"<?xml version="1.0" encoding="UTF-8"?><s:Envelope xmlns:s="http://www.w3.org/2003/05/soap-envelope">{header}<s:Body>{body}</s:Body></s:Envelope>"#);
    let post = format!("POST {path} HTTP/1.1\r\nHost: {host}:{port}\r\nContent-Type: application/soap+xml; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{xml}", xml.len());
    let mut s = timeout(Duration::from_secs(2), TcpStream::connect((host, port))).await.ok()?.ok()?;
    let answer = timeout(Duration::from_secs(8), async {
        s.write_all(post.as_bytes()).await.ok()?;
        let mut all = vec![];
        // one that keeps the line open is done when its message is whole
        while all.len() < BIGGEST as usize && !complete(&all) {
            if s.read_buf(&mut all).await.ok()? == 0 {
                break;
            }
        }
        Some(all)
    })
    .await
    .ok()??;
    let answer = String::from_utf8_lossy(&answer).into_owned();
    if answer.split(' ').nth(1) == Some("401") {
        return Some("NotAuthorized".into());
    }
    let xml = answer.split_once("\r\n\r\n")?.1;
    xml.contains("Envelope").then(|| xml.to_string())
}

fn complete(answer: &[u8]) -> bool {
    let tail = &answer[answer.len().saturating_sub(64)..];
    String::from_utf8_lossy(tail).trim_end().trim_end_matches('0').trim_end().ends_with("Envelope>")
}

fn refused(xml: &str) -> bool {
    ["NotAuthorized", "Not Authorized", "FailedAuthentication", "not authorized"].iter().any(|w| xml.contains(w))
}

/// The camera's own time, UTC seconds.
fn clock(xml: &str) -> Option<i64> {
    let utc = inner(xml, "UTCDateTime").into_iter().next()?;
    let n = |tag: &str| text(utc, tag)?.parse::<i16>().ok();
    let small = |tag: &str| i8::try_from(n(tag)?).ok();
    let t = jiff::civil::DateTime::new(n("Year")?, small("Month")?, small("Day")?, small("Hour")?, small("Minute")?, small("Second")?, 0).ok()?;
    Some(t.to_zoned(jiff::tz::TimeZone::UTC).ok()?.timestamp().as_second())
}

/// Host, port and path of an `http://` address.
fn url(u: &str) -> Option<(&str, u16, &str)> {
    let rest = u.strip_prefix("http://")?;
    let (hp, path) = rest.find('/').map_or((rest, "/"), |i| rest.split_at(i));
    let (h, p) = hp.rsplit_once(':').and_then(|(h, p)| Some((h, p.parse().ok()?))).unwrap_or((hp, 80));
    Some((h, p, path))
}

/// The elements of a name, whatever their prefix: each one's `token` and what's inside. (None of the
/// names asked for here holds another of the same name.)
fn tagged<'a>(xml: &'a str, name: &str) -> Vec<(String, &'a str)> {
    let mut out = vec![];
    let mut at = 0;
    while let Some(i) = xml[at..].find('<').map(|i| at + i) {
        let Some(end) = xml[i..].find('>').map(|n| i + n) else { break };
        let tag = &xml[i + 1..end];
        at = end + 1;
        let full = tag.split([' ', '\t', '\r', '\n', '/']).next().unwrap_or("");
        if full.is_empty() || full.rsplit(':').next() != Some(name) || tag.ends_with('/') {
            continue;
        }
        let Some(close) = xml[at..].find(&format!("</{full}>")).map(|n| at + n) else { continue };
        let token = tag.split_once("token=").and_then(|(_, t)| t.get(1..)?.split(['"', '\'']).next()).unwrap_or("");
        out.push((unescape(token), &xml[at..close]));
        at = close;
    }
    out
}

fn inner<'a>(xml: &'a str, name: &str) -> Vec<&'a str> {
    tagged(xml, name).into_iter().map(|t| t.1).collect()
}

fn text(xml: &str, name: &str) -> Option<String> {
    inner(xml, name).first().map(|s| unescape(s.trim()))
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&#38;", "&").replace("&amp;", "&")
}

fn uuid() -> String {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("random bytes");
    let h = domain::hex(&b);
    format!("{}-{}-4{}-a{}-{}", &h[..8], &h[8..12], &h[13..16], &h[17..20], &h[20..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_says_where_and_who() {
        let xml = r#"<?xml version="1.0"?><SOAP-ENV:Envelope><SOAP-ENV:Body><d:ProbeMatches><d:ProbeMatch><d:Scopes>onvif://www.onvif.org/type/video_encoder onvif://www.onvif.org/name/TP-Link%20Tapo%20C200 onvif://www.onvif.org/hardware/C200</d:Scopes><d:XAddrs>http://10.9.9.9:2020/onvif/device_service</d:XAddrs></d:ProbeMatch></d:ProbeMatches></SOAP-ENV:Body></SOAP-ENV:Envelope>"#;
        let from = "192.168.1.30".parse().unwrap();
        assert_eq!(answer(xml, from), Some(Seen { address: "192.168.1.30:2020".into(), name: "TP-Link Tapo C200".into() }));
        assert_eq!(answer("<a>hello</a>", from), None);
        assert_eq!(answer("<", from), None);
    }

    const RECORDER: &str = r#"<trt:GetProfilesResponse>
        <trt:Profiles fixed="true" token="big1"><tt:VideoSourceConfiguration token="v"><tt:SourceToken>src1</tt:SourceToken></tt:VideoSourceConfiguration><tt:VideoEncoderConfiguration token="e"><tt:Resolution><tt:Width>3840</tt:Width><tt:Height>2160</tt:Height></tt:Resolution></tt:VideoEncoderConfiguration></trt:Profiles>
        <trt:Profiles token="hd1"><tt:VideoSourceConfiguration><tt:SourceToken>src1</tt:SourceToken></tt:VideoSourceConfiguration><tt:VideoEncoderConfiguration><tt:Resolution><tt:Width>1920</tt:Width><tt:Height>1080</tt:Height></tt:Resolution></tt:VideoEncoderConfiguration></trt:Profiles>
        <trt:Profiles token="low1"><tt:VideoSourceConfiguration><tt:SourceToken>src1</tt:SourceToken></tt:VideoSourceConfiguration><tt:VideoEncoderConfiguration><tt:Resolution><tt:Width>640</tt:Width><tt:Height>360</tt:Height></tt:Resolution></tt:VideoEncoderConfiguration></trt:Profiles>
        <trt:Profiles token="big2"><tt:VideoSourceConfiguration><tt:SourceToken>src2</tt:SourceToken></tt:VideoSourceConfiguration><tt:VideoEncoderConfiguration><tt:Resolution><tt:Width>2560</tt:Width><tt:Height>1440</tt:Height></tt:Resolution></tt:VideoEncoderConfiguration></trt:Profiles>
        </trt:GetProfilesResponse>"#;

    #[test]
    fn one_video_per_picture_up_to_1080_lines() {
        assert_eq!(best(RECORDER), [("hd1".into(), Some("low1".into())), ("big2".into(), None)]);
        assert_eq!(best(""), []);
        // H.265 in the best size, and H.264 good enough: that one can be kept as it is
        let p = |t: &str, e: &str, h: u32| {
            format!("<Profiles token=\"{t}\"><SourceToken>s</SourceToken><VideoEncoderConfiguration><Encoding>{e}</Encoding><Height>{h}</Height></VideoEncoderConfiguration></Profiles>")
        };
        let one = |ps: &[String]| best(&ps.concat())[0].clone();
        assert_eq!(one(&[p("a", "H265", 1080), p("b", "H264", 720), p("c", "H264", 360)]), ("b".into(), Some("c".into())));
        assert_eq!(one(&[p("a", "H265", 1080), p("b", "H264", 480)]), ("a".into(), Some("b".into())));
    }

    #[test]
    fn where_a_video_is() {
        assert_eq!(stream_at("rtsp://a:b@10.0.0.2:8554/live?x=1"), Some((8554, "/live?x=1".into())));
        assert_eq!(stream_at("rtsp://10.0.0.2/s1"), Some((554, "/s1".into())));
        assert_eq!(stream_at("http://10.0.0.2/s1"), None);
        assert_eq!(url("http://10.0.0.2:8000/onvif/Media"), Some(("10.0.0.2", 8000, "/onvif/Media")));
        assert_eq!(unescape("a?x=1&amp;y=2"), "a?x=1&y=2");
    }

    #[test]
    fn a_camera_with_a_wrong_clock() {
        let xml = "<tt:UTCDateTime><tt:Time><tt:Hour>0</tt:Hour><tt:Minute>1</tt:Minute><tt:Second>5</tt:Second></tt:Time><tt:Date><tt:Year>1970</tt:Year><tt:Month>1</tt:Month><tt:Day>1</tt:Day></tt:Date></tt:UTCDateTime>";
        assert_eq!(clock(xml), Some(65));
        assert_eq!(clock("<x/>"), None);
    }

    /// A camera whose clock is an hour ahead, and which checks the login as real ones do.
    async fn camera(password: &'static str) -> u16 {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = l.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = l.accept().await {
                let mut q = vec![];
                while !complete(&q) {
                    s.read_buf(&mut q).await.unwrap();
                }
                let q = String::from_utf8(q).unwrap();
                let now = jiff::Timestamp::now().as_second() + 3600;
                let signed = || {
                    let (nonce, created) = (BASE64_STANDARD.decode(text(&q, "Nonce")?).ok()?, text(&q, "Created")?);
                    let fresh = (created.parse::<jiff::Timestamp>().ok()?.as_second() - now).abs() < 5;
                    let digest = Sha1::new().chain_update(nonce).chain_update(&created).chain_update(password).finalize();
                    Some(fresh && text(&q, "Password")? == BASE64_STANDARD.encode(digest))
                };
                let body = if q.contains("GetSystemDateAndTime") {
                    let t = jiff::Timestamp::from_second(now).unwrap().to_zoned(jiff::tz::TimeZone::UTC);
                    format!(
                        "<tt:UTCDateTime><tt:Hour>{}</tt:Hour><tt:Minute>{}</tt:Minute><tt:Second>{}</tt:Second><tt:Year>{}</tt:Year><tt:Month>{}</tt:Month><tt:Day>{}</tt:Day></tt:UTCDateTime>",
                        t.hour(),
                        t.minute(),
                        t.second(),
                        t.year(),
                        t.month(),
                        t.day()
                    )
                } else if signed() != Some(true) {
                    "<s:Fault><s:Code>ter:NotAuthorized</s:Code></s:Fault>".into()
                } else if q.contains("GetCapabilities") {
                    "<tt:Media><tt:XAddr>http://10.1.1.1/media/here</tt:XAddr></tt:Media>".into()
                } else if q.contains("GetProfiles") {
                    assert!(q.starts_with("POST /media/here "));
                    RECORDER.into()
                } else {
                    format!("<tt:Uri>rtsp://10.1.1.1:8554/{}?a=1&amp;b=2</tt:Uri>", text(&q, "ProfileToken").unwrap())
                };
                let xml = format!("<s:Envelope>{body}</s:Envelope>");
                s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{xml}", xml.len()).as_bytes()).await.unwrap();
            }
        });
        port
    }

    #[tokio::test]
    async fn a_camera_tells_where_its_videos_are() {
        let port = camera("right").await;
        let login = |p: &str| WifiLogin { login_name: "me".into(), password: p.into() };
        let got = streams("127.0.0.1", Some(port), &login("right")).await.unwrap().unwrap();
        assert_eq!(got.iter().map(|s| (s.view.as_str(), s.name.as_str())).collect::<Vec<_>>(), [("rtsp://127.0.0.1:8554/hd1?a=1&b=2", "Camera 1"), ("rtsp://127.0.0.1:8554/big2?a=1&b=2", "Camera 2")]);
        assert_eq!(got.iter().map(|s| s.small.as_deref()).collect::<Vec<_>>(), [Some("rtsp://127.0.0.1:8554/low1?a=1&b=2"), None]);
        assert_eq!(streams("127.0.0.1", Some(port), &login("wrong")).await, Some(Err(WifiTrouble::Login)));
        assert_eq!(streams("127.0.0.1", Some(1), &login("x")).await, None, "nothing there");
    }

    #[test]
    fn the_password_goes_out_only_as_a_digest() {
        let l = WifiLogin { login_name: "a<b".into(), password: "secret-word".into() };
        let h = Login { login: &l, ahead: 0 }.header();
        assert!(h.contains("a&lt;b") && h.contains("PasswordDigest") && !h.contains("secret-word"));
    }
}
