//! How the recaps program is used.

pub(crate) const RECAPS_USAGE: &str = "usage:
  homecamd recaps
      every 10 minutes, build the recaps of finished days that lack one, at low priority.
      Environment: STORE_DIR, HOME_ID and INDEX_FILE (as the computer's)
  homecamd recaps once
      one pass now using STORE_DIR and HOME_ID from the environment (ideal for a systemd timer)
  homecamd recaps build <store dir> <home_id> <camera> <YYYY-MM-DD> <time zone> <out dir>
      build one day's recap (recap.jpg, recap.mp4) into a folder, for trying it out
  homecamd recaps once <store dir> <home_id> <time zone> [YYYY-MM-DD]
      one pass now (as if that day were today)
  homecamd recaps add <store dir> <home_id> <camera> <YYYY-MM-DD> <time zone> <dir>
      add a recap made elsewhere (dir/recap.jpg, dir/recap.mp4) for a day from before the
      store (e.g. built from old recordings)";
