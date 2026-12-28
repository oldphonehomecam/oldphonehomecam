//! homecamd-recognition: recognises what moved, for the cameras whose owner turned that on. Its own
//! low-priority process: the home computer starts it, and shares the home's store with it. It reads a
//! recording's picture and writes the record again with what it saw; that goes to the server like
//! any record. The pictures go nowhere.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use domain::{Kind, Ms, Piece, Recognition, Recording};
use recognition::model::{self, Error, Model};
use recognition::Picture;
use storage::db::Store;

fn die(msg: &str) -> ! {
    eprintln!("homecamd-recognition: {msg}");
    std::process::exit(2)
}

fn opt_env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.is_empty())
}

fn need_env(k: &str, usage: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| die(&format!("{k} is not set\n\n{usage}")))
}

fn end_with_parent(end: impl FnOnce() + Send + 'static) {
    if opt_env("END_WITH_PARENT").is_some() {
        platform::end_with_parent(end);
    }
}

fn open_store(dir: &Path) -> Store {
    Store::open_with(dir, opt_env("INDEX_FILE").as_deref().map(Path::new)).unwrap_or_else(|e| die(&e.to_string()))
}

fn now_ms() -> Ms {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as Ms)
}

fn approved(st: &Store, camera: &str) -> bool {
    !camera.starts_with("k-") || st.get(&format!("camera_ok:{camera}")).ok().flatten().is_some()
}

fn is_deleted(st: &Store, home_id: &str, camera: &str, recording: &str) -> bool {
    st.get(&format!("deleted:{home_id}/{camera}/{recording}")).ok().flatten().is_some()
}

const USAGE: &str = "usage:
  homecamd-recognition
      recognise what moves on the cameras that have it on (the computer starts this).
      Environment: STORE_DIR, HOME_ID and INDEX_FILE (as the computer's); SEE_MODEL_URL (optional:
      where to get the model)
  homecamd-recognition try <model dir> <picture.jpg> [x0,y0,x1,y1]...
      what it sees in a picture, where something moved (shares of its width and height; none:
      all of it)";
/// how often it looks for new recordings
const EVERY: Duration = Duration::from_secs(3);
/// recordings older than this are left as they are
const BACK: Ms = 24 * 3_600_000;

/// Finished recordings of the last day that nobody looked at, on cameras that want it.
fn waiting(st: &Store, home_id: &str, unreadable: &HashSet<String>) -> Result<Vec<Recording>, Error> {
    let now = now_ms();
    let mut out = vec![];
    for c in st.cameras(home_id)?.iter().filter(|c| c.settings.recognise && approved(st, &c.id)) {
        let new = st.recordings(home_id, &c.id, now - BACK, now)?;
        out.extend(new.into_iter().filter(|p| p.is_movement() && !p.open && p.recognition.is_none() && p.picture.as_ref().is_some_and(|h| !unreadable.contains(h) && st.has(h).unwrap_or(false))));
    }
    // what happened last first
    out.sort_by_key(|p| std::cmp::Reverse(p.start));
    Ok(out)
}

/// The record again, with what was seen: nothing, if the owner deleted it or it changed meanwhile.
fn keep(st: &mut Store, was: &Recording, recognition: Recognition) -> Result<(), Error> {
    if is_deleted(st, &was.home_id, &was.camera, &was.id) || st.recording(&was.home_id, &was.camera, &was.id)?.as_ref() != Some(was) {
        return Ok(());
    }
    let p = Recording { rev: was.rev + 1, recognition: Some(recognition), ..was.clone() };
    let json = serde_json::to_vec(&p)?;
    st.put(&Piece::new(&p.home_id, &p.camera, Kind::Recording, p.start, p.end, Some(&p.id), p.rev, &json), &json)?;
    Ok(())
}

fn pass(st: &mut Store, home_id: &str, models: &Path, unreadable: &mut HashSet<String>) -> Result<(), Error> {
    let waiting = waiting(st, home_id, unreadable)?;
    if waiting.is_empty() {
        return Ok(());
    }
    // loaded when there's something to see (it takes milliseconds), and let go after
    let model = Model::load(&model::file(models, opt_env("SEE_MODEL_URL").as_deref())?)?;
    for p in waiting {
        let hash = p.picture.clone().unwrap_or_default();
        let picture = st.read(&hash).ok().flatten().ok_or_else(|| "its file is gone".to_string()).and_then(|b| Picture::jpeg(&b));
        match picture {
            Ok(picture) => keep(st, &p, Recognition { by: model::NAME.into(), sightings: recognition::look(&model, &picture, &p.boxes)? })?,
            Err(e) => {
                eprintln!("homecamd-recognition: the picture of {}/{}: {e}", p.camera, p.id);
                unreadable.insert(hash);
            }
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("try") if args.len() >= 3 => {
            let r = (|| -> Result<(), Error> {
                let model = Model::load(&model::file(Path::new(&args[1]), opt_env("SEE_MODEL_URL").as_deref())?)?;
                let picture = Picture::jpeg(&std::fs::read(&args[2])?)?;
                let mut boxes = vec![];
                for a in &args[3..] {
                    let v = a.split(',').map(str::parse).collect::<Result<Vec<f32>, _>>()?;
                    boxes.push(<[f32; 4]>::try_from(v).map_err(|_| "four numbers")?);
                }
                if boxes.is_empty() {
                    boxes.push([0.0, 0.0, 1.0, 1.0]);
                }
                println!("{}", serde_json::to_string(&recognition::look(&model, &picture, &boxes)?)?);
                Ok(())
            })();
            r.unwrap_or_else(|e| die(&e.to_string()));
        }
        None => {
            // recording and the home computer come first
            platform::lowest_priority();
            end_with_parent(|| std::process::exit(0));
            let (root, home_id) = (PathBuf::from(need_env("STORE_DIR", USAGE)), need_env("HOME_ID", USAGE));
            let mut st = open_store(&root);
            let mut unreadable = HashSet::new();
            let mut wait = EVERY;
            loop {
                match pass(&mut st, &home_id, &root.join("models"), &mut unreadable) {
                    Ok(()) => wait = EVERY,
                    Err(e) => {
                        // no internet for the model, say: it needn't ask every 3 seconds
                        wait = (wait * 2).min(Duration::from_secs(600));
                        eprintln!("homecamd-recognition: {e}; again in {} s", wait.as_secs());
                    }
                }
                std::thread::sleep(wait);
            }
        }
        _ => die(USAGE),
    }
}
