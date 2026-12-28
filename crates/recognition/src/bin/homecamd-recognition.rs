//! homecamd-recognition: recognises what moved, for the cameras whose owner turned that on. Its own
//! low-priority process: the home computer starts it, and shares the home's store with it. It reads a
//! recording's picture and writes the record again with what it saw; that goes to the server like
//! any record. The pictures go nowhere.

use std::path::Path;

use recognition::{ends_with_parent, model_url, recognise_recordings, try_picture, Settings};
use storage::Store;

fn die(msg: &str) -> ! {
    eprintln!("homecamd-recognition: {msg}");
    std::process::exit(2)
}

const USAGE: &str = "usage:
  homecamd-recognition
      recognise what moves on the cameras that have it on (the computer starts this).
      Environment: STORE_DIR, HOME_ID and INDEX_FILE (as the computer's); SEE_MODEL_URL (optional:
      where to get the model)
  homecamd-recognition try <model dir> <picture.jpg> [x0,y0,x1,y1]...
      what it sees in a picture, where something moved (shares of its width and height; none:
      all of it)";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("try") if args.len() >= 3 => {
            try_picture(
                Path::new(&args[1]),
                model_url().as_deref(),
                Path::new(&args[2]),
                &args[3..],
            )
            .unwrap_or_else(|e| die(&e.to_string()));
        }
        None => {
            // recording and the home computer come first
            platform::lowest_priority();
            if ends_with_parent() {
                platform::end_with_parent(|| std::process::exit(0));
            }
            let settings = Settings::read().unwrap_or_else(|e| die(&format!("{e}\n\n{USAGE}")));
            let mut st =
                Store::open_with(&settings.root, settings.index.as_deref()).unwrap_or_else(|e| die(&e.to_string()));
            recognise_recordings(&mut st, &settings);
        }
        _ => die(USAGE),
    }
}
