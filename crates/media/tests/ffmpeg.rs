//! Checks the writer and the splitter against ffmpeg (skipped when ffmpeg is not installed).
use std::process::Command;

use media::{fragment, init_segment, split, Codec, Sample, Track};

fn ffmpeg(args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("ffmpeg").args(["-v", "error", "-nostdin"]).args(args).output().ok()?;
    assert!(out.status.success(), "ffmpeg failed: {}", String::from_utf8_lossy(&out.stderr));
    Some(out.stdout)
}

fn nals(b: &[u8]) -> Vec<&[u8]> {
    let mut v = vec![];
    let mut i = 0;
    let mut start = None;
    while i + 3 <= b.len() {
        if b[i] == 0 && b[i + 1] == 0 && b[i + 2] == 1 {
            if let Some(s) = start {
                let mut e = i;
                while e > s && b[e - 1] == 0 {
                    e -= 1;
                }
                v.push(&b[s..e]);
            }
            i += 3;
            start = Some(i);
        } else {
            i += 1;
        }
    }
    if let Some(s) = start {
        v.push(&b[s..]);
    }
    v
}

#[test]
fn ffmpeg_decodes_what_we_write() {
    // 6 s of baseline H.264, 10 fps, a keyframe every 2 s, with access unit delimiters
    let Some(es) = ffmpeg(&[
        "-f",
        "lavfi",
        "-i",
        "testsrc=size=320x240:rate=10:duration=6",
        "-pix_fmt",
        "yuv420p",
        "-c:v",
        "libx264",
        "-profile:v",
        "baseline",
        "-g",
        "20",
        "-bsf:v",
        "h264_metadata=aud=insert",
        "-f",
        "h264",
        "-",
    ]) else {
        return;
    };
    let (mut sps, mut pps) = (None, None);
    let mut aus: Vec<(Vec<u8>, bool)> = vec![];
    for n in nals(&es) {
        match n[0] & 0x1f {
            9 => aus.push((vec![], false)),
            7 => sps = Some(n.to_vec()),
            8 => pps = Some(n.to_vec()),
            t => {
                let au = aus.last_mut().unwrap();
                au.0.extend_from_slice(&(n.len() as u32).to_be_bytes());
                au.0.extend_from_slice(n);
                au.1 |= t == 5;
            }
        }
    }
    let (sps, pps) = (sps.unwrap(), pps.unwrap());
    let mut avcc = vec![1, sps[1], sps[2], sps[3], 0xff, 0xe1];
    avcc.extend_from_slice(&(sps.len() as u16).to_be_bytes());
    avcc.extend_from_slice(&sps);
    avcc.push(1);
    avcc.extend_from_slice(&(pps.len() as u16).to_be_bytes());
    avcc.extend_from_slice(&pps);
    assert_eq!(aus.len(), 60);

    let track = Track { codec: Codec::Avc { avcc }, width: 320, height: 240 };
    let mut file = media::tag_init(&init_segment(&track), "p1796845997000");
    let samples: Vec<Sample<'_>> = aus.iter().enumerate().map(|(i, (d, key))| Sample { data: d, time: i as i64 * 100_000, duration: 100_000, key: *key }).collect();
    for (g, gop) in samples.chunks(20).enumerate() {
        assert!(gop[0].key);
        file.extend(fragment(g as u32 + 1, gop));
    }
    let path = std::env::temp_dir().join(format!("media-test-{}.mp4", std::process::id()));
    std::fs::write(&path, &file).unwrap();
    let probe = Command::new("ffprobe")
        .args(["-v", "error", "-count_frames", "-select_streams", "v:0", "-show_entries", "stream=nb_read_frames,codec_name,width,height", "-of", "csv=p=0"])
        .arg(&path)
        .output()
        .unwrap();
    let decode = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(&path).args(["-f", "null", "-"]).output().unwrap();
    std::fs::remove_file(&path).ok();
    assert_eq!(String::from_utf8_lossy(&probe.stdout).trim(), "h264,320,240,60", "{}", String::from_utf8_lossy(&probe.stderr));
    assert!(decode.stderr.is_empty(), "decode errors: {}", String::from_utf8_lossy(&decode.stderr));

    // a written file with only the middle fragment still plays (a piece is self-contained)
    let s = split(&file).unwrap();
    let mut middle = s.init.clone();
    middle.extend_from_slice(&s.fragments[1].bytes);
    let path = std::env::temp_dir().join(format!("media-test-mid-{}.mp4", std::process::id()));
    std::fs::write(&path, &middle).unwrap();
    let probe = Command::new("ffprobe").args(["-v", "error", "-count_frames", "-show_entries", "stream=nb_read_frames", "-of", "csv=p=0"]).arg(&path).output().unwrap();
    std::fs::remove_file(&path).ok();
    assert_eq!(String::from_utf8_lossy(&probe.stdout).trim(), "20");
}

#[test]
fn splits_an_ffmpeg_fragmented_mp4() {
    let Some(mp4) = ffmpeg(&[
        "-f",
        "lavfi",
        "-i",
        "testsrc=size=320x240:rate=10:duration=6",
        "-pix_fmt",
        "yuv420p",
        "-c:v",
        "libx264",
        "-g",
        "20",
        "-movflags",
        "frag_keyframe+empty_moov+default_base_moof",
        "-f",
        "mp4",
        "-",
    ]) else {
        return;
    };
    let s = split(&mp4).unwrap();
    let t = s.track.unwrap();
    assert_eq!((t.width, t.height), (320, 240));
    assert!(t.codec_string().starts_with("avc1.64"), "{}", t.codec_string());
    assert_eq!(s.fragments.len(), 3);
    for (i, f) in s.fragments.iter().enumerate() {
        assert!(f.key);
        assert_eq!(f.samples, 20);
        assert_eq!(f.start, i as i64 * 2_000_000);
        assert_eq!(f.duration, 2_000_000);
    }
}
