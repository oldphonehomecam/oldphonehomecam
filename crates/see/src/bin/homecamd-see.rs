//! homecamd-see: recognises what moved, for the cameras whose owner turned that on. Its own
//! low-priority process: the agent starts it, and shares the home's store with it. It reads a
//! recording's picture and writes the record again with what it saw; that goes to the server like
//! any record. The pictures go nowhere.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use proto::{Kind, Look, Ms, Period, Piece};
use see::model::{self, Error, Model};
use see::Picture;
use store::db::Store;

fn die(msg: &str) -> ! {
    eprintln!("homecamd-see: {msg}");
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
        os::end_with_parent(end);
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

fn is_deleted(st: &Store, site: &str, camera: &str, period: &str) -> bool {
    st.get(&format!("deleted:{site}/{camera}/{period}")).ok().flatten().is_some()
}

const USAGE: &str = "usage:
  homecamd-see
      recognise what moves on the cameras that have it on (the agent starts this).
      Environment: STORE_DIR, SITE and INDEX_FILE (as the agent's); SEE_MODEL_URL (optional:
      where to get the model)
  homecamd-see try <model dir> <picture.jpg> [x0,y0,x1,y1]...
      what it sees in a picture, where something moved (shares of its width and height; none:
      all of it)";
/// how often it looks for new recordings
const EVERY: Duration = Duration::from_secs(3);
/// recordings older than this are left as they are
const BACK: Ms = 24 * 3_600_000;

/// Finished recordings of the last day that nobody looked at, on cameras that want it.
fn waiting(st: &Store, site: &str, unreadable: &HashSet<String>) -> Result<Vec<Period>, Error> {
    let now = now_ms();
    let mut out = vec![];
    for c in st.cameras(site)?.iter().filter(|c| c.settings.recognise && approved(st, &c.id)) {
        let new = st.periods(site, &c.id, now - BACK, now)?;
        out.extend(new.into_iter().filter(|p| p.is_movement() && !p.open && p.look.is_none() && p.picture.as_ref().is_some_and(|h| !unreadable.contains(h) && st.has(h).unwrap_or(false))));
    }
    // what happened last first
    out.sort_by_key(|p| std::cmp::Reverse(p.start));
    Ok(out)
}

/// The record again, with what was seen: nothing, if the owner deleted it or it changed meanwhile.
fn keep(st: &mut Store, was: &Period, look: Look) -> Result<(), Error> {
    if is_deleted(st, &was.site, &was.camera, &was.id) || st.period(&was.site, &was.camera, &was.id)?.as_ref() != Some(was) {
        return Ok(());
    }
    let p = Period { rev: was.rev + 1, look: Some(look), ..was.clone() };
    let json = serde_json::to_vec(&p)?;
    st.put(&Piece::new(&p.site, &p.camera, Kind::Period, p.start, p.end, Some(&p.id), p.rev, &json), &json)?;
    Ok(())
}

fn pass(st: &mut Store, site: &str, models: &Path, unreadable: &mut HashSet<String>) -> Result<(), Error> {
    let waiting = waiting(st, site, unreadable)?;
    if waiting.is_empty() {
        return Ok(());
    }
    // loaded when there's something to see (it takes milliseconds), and let go after
    let model = Model::load(&model::file(models, opt_env("SEE_MODEL_URL").as_deref())?)?;
    for p in waiting {
        let hash = p.picture.clone().unwrap_or_default();
        let picture = st.read(&hash).ok().flatten().ok_or_else(|| "its file is gone".to_string()).and_then(|b| Picture::jpeg(&b));
        match picture {
            Ok(picture) => keep(st, &p, Look { by: model::NAME.into(), seen: see::look(&model, &picture, &p.boxes)? })?,
            Err(e) => {
                eprintln!("homecamd-see: the picture of {}/{}: {e}", p.camera, p.id);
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
                println!("{}", serde_json::to_string(&see::look(&model, &picture, &boxes)?)?);
                Ok(())
            })();
            r.unwrap_or_else(|e| die(&e.to_string()));
        }
        None => {
            // recording and the agent come first
            os::lowest_priority();
            end_with_parent(|| std::process::exit(0));
            let (root, site) = (PathBuf::from(need_env("STORE_DIR", USAGE)), need_env("SITE", USAGE));
            let mut st = open_store(&root);
            let mut unreadable = HashSet::new();
            let mut wait = EVERY;
            loop {
                match pass(&mut st, &site, &root.join("models"), &mut unreadable) {
                    Ok(()) => wait = EVERY,
                    Err(e) => {
                        // no internet for the model, say: it needn't ask every 3 seconds
                        wait = (wait * 2).min(Duration::from_secs(600));
                        eprintln!("homecamd-see: {e}; again in {} s", wait.as_secs());
                    }
                }
                std::thread::sleep(wait);
            }
        }
        _ => die(USAGE),
    }
}
