//! ffmpeg decodes what the writer writes.

use std::process::Command;

use media::{fragment, init_segment, split, Codec, Sample, Track};

use crate::h264::{stream, Stream};

/// The whole video, a fragment for each keyframe.
fn written(Stream { avcc, frames: aus }: Stream) -> Vec<u8> {
    let track = Track {
        codec: Codec::Avc { avcc },
        width: 320,
        height: 240,
    };
    let mut file = media::tag_init(&init_segment(&track), "p1796845997000");
    let samples: Vec<Sample<'_>> = aus
        .iter()
        .enumerate()
        .map(|(i, (d, key))| Sample {
            data: d,
            time: i as i64 * 100_000,
            duration: 100_000,
            key: *key,
        })
        .collect();
    for (g, gop) in samples.chunks(20).enumerate() {
        assert!(gop[0].key);
        file.extend(fragment(g as u32 + 1, gop));
    }
    file
}

fn all_of_it_plays(file: &[u8]) {
    let path = std::env::temp_dir().join(format!("media-test-{}.mp4", std::process::id()));
    std::fs::write(&path, file).unwrap();
    let probe = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-count_frames",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=nb_read_frames,codec_name,width,height",
            "-of",
            "csv=p=0",
        ])
        .arg(&path)
        .output()
        .unwrap();
    let decode = Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(&path)
        .args(["-f", "null", "-"])
        .output()
        .unwrap();
    std::fs::remove_file(&path).ok();
    assert_eq!(
        String::from_utf8_lossy(&probe.stdout).trim(),
        "h264,320,240,60",
        "{}",
        String::from_utf8_lossy(&probe.stderr)
    );
    assert!(
        decode.stderr.is_empty(),
        "decode errors: {}",
        String::from_utf8_lossy(&decode.stderr)
    );
}

fn its_middle_plays(file: &[u8]) {
    // a written file with only the middle fragment still plays (a piece is self-contained)
    let s = split(file).unwrap();
    let mut middle = s.init.clone();
    middle.extend_from_slice(&s.fragments[1].bytes);
    let path = std::env::temp_dir().join(format!("media-test-mid-{}.mp4", std::process::id()));
    std::fs::write(&path, &middle).unwrap();
    let probe = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-count_frames",
            "-show_entries",
            "stream=nb_read_frames",
            "-of",
            "csv=p=0",
        ])
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(&path).ok();
    assert_eq!(String::from_utf8_lossy(&probe.stdout).trim(), "20");
}

#[test]
fn ffmpeg_decodes_what_we_write() {
    let Some(stream) = stream() else {
        return;
    };
    assert_eq!(stream.frames.len(), 60);
    let file = written(stream);
    all_of_it_plays(&file);
    its_middle_plays(&file);
}
