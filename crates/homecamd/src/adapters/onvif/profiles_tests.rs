//! The best video of each picture.

use crate::adapters::onvif::profiles::best;

pub(crate) const RECORDER: &str = r#"<trt:GetProfilesResponse>
    <trt:Profiles fixed="true" token="big1"><tt:VideoSourceConfiguration token="v"><tt:SourceToken>src1</tt:SourceToken></tt:VideoSourceConfiguration><tt:VideoEncoderConfiguration token="e"><tt:Resolution><tt:Width>3840</tt:Width><tt:Height>2160</tt:Height></tt:Resolution></tt:VideoEncoderConfiguration></trt:Profiles>
    <trt:Profiles token="hd1"><tt:VideoSourceConfiguration><tt:SourceToken>src1</tt:SourceToken></tt:VideoSourceConfiguration><tt:VideoEncoderConfiguration><tt:Resolution><tt:Width>1920</tt:Width><tt:Height>1080</tt:Height></tt:Resolution></tt:VideoEncoderConfiguration></trt:Profiles>
    <trt:Profiles token="low1"><tt:VideoSourceConfiguration><tt:SourceToken>src1</tt:SourceToken></tt:VideoSourceConfiguration><tt:VideoEncoderConfiguration><tt:Resolution><tt:Width>640</tt:Width><tt:Height>360</tt:Height></tt:Resolution></tt:VideoEncoderConfiguration></trt:Profiles>
    <trt:Profiles token="big2"><tt:VideoSourceConfiguration><tt:SourceToken>src2</tt:SourceToken></tt:VideoSourceConfiguration><tt:VideoEncoderConfiguration><tt:Resolution><tt:Width>2560</tt:Width><tt:Height>1440</tt:Height></tt:Resolution></tt:VideoEncoderConfiguration></trt:Profiles>
    </trt:GetProfilesResponse>"#;

#[test]
fn one_video_per_picture_up_to_1080_lines() {
    assert_eq!(
        best(RECORDER),
        [("hd1".into(), Some("low1".into())), ("big2".into(), None)]
    );
    assert_eq!(best(""), []);
    // H.265 in the best size, and H.264 good enough: that one can be kept as it is
    let p = |t: &str, e: &str, h: u32| {
        format!("<Profiles token=\"{t}\"><SourceToken>s</SourceToken><VideoEncoderConfiguration><Encoding>{e}</Encoding><Height>{h}</Height></VideoEncoderConfiguration></Profiles>")
    };
    let one = |ps: &[String]| best(&ps.concat())[0].clone();
    assert_eq!(
        one(&[p("a", "H265", 1080), p("b", "H264", 720), p("c", "H264", 360)]),
        ("b".into(), Some("c".into()))
    );
    assert_eq!(
        one(&[p("a", "H265", 1080), p("b", "H264", 480)]),
        ("a".into(), Some("b".into()))
    );
}
