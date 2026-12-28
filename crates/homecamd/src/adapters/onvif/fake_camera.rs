//! A camera that stands in for a real one in the tests.

use base64::prelude::{Engine, BASE64_STANDARD};
use sha1::{Digest, Sha1};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::adapters::onvif::ask::complete;
use crate::adapters::onvif::profiles_tests::RECORDER;
use crate::adapters::onvif::xml::text;

/// A camera whose clock is an hour ahead, and which checks the login as real ones do.
pub(crate) async fn camera(password: &'static str) -> u16 {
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
                let digest = Sha1::new()
                    .chain_update(nonce)
                    .chain_update(&created)
                    .chain_update(password)
                    .finalize();
                Some(fresh && text(&q, "Password")? == BASE64_STANDARD.encode(digest))
            };
            let body = if q.contains("GetSystemDateAndTime") {
                let t = jiff::Timestamp::from_second(now)
                    .unwrap()
                    .to_zoned(jiff::tz::TimeZone::UTC);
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
                format!(
                    "<tt:Uri>rtsp://10.1.1.1:8554/{}?a=1&amp;b=2</tt:Uri>",
                    text(&q, "ProfileToken").unwrap()
                )
            };
            let xml = format!("<s:Envelope>{body}</s:Envelope>");
            s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{xml}", xml.len()).as_bytes())
                .await
                .unwrap();
        }
    });
    port
}
