//! What an answer says.

use crate::adapters::onvif::find::{answer, Seen};

#[test]
fn an_answer_says_where_and_who() {
    let xml = r#"<?xml version="1.0"?><SOAP-ENV:Envelope><SOAP-ENV:Body><d:ProbeMatches><d:ProbeMatch><d:Scopes>onvif://www.onvif.org/type/video_encoder onvif://www.onvif.org/name/TP-Link%20Tapo%20C200 onvif://www.onvif.org/hardware/C200</d:Scopes><d:XAddrs>http://10.9.9.9:2020/onvif/device_service</d:XAddrs></d:ProbeMatch></d:ProbeMatches></SOAP-ENV:Body></SOAP-ENV:Envelope>"#;
    let from = "192.168.1.30".parse().unwrap();
    assert_eq!(
        answer(xml, from),
        Some(Seen {
            address: "192.168.1.30:2020".into(),
            name: "TP-Link Tapo C200".into()
        })
    );
    assert_eq!(answer("<a>hello</a>", from), None);
    assert_eq!(answer("<", from), None);
}
