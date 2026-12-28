-- What the index holds.
-- (columns named `key` and `end`, as in every home's index)
-- noqa: disable=RF04
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA cache_size = -2000;
PRAGMA journal_size_limit = 4194304;
PRAGMA temp_store = MEMORY;
CREATE TABLE IF NOT EXISTS pieces (
    hash TEXT PRIMARY KEY, home_id TEXT NOT NULL, camera TEXT NOT NULL, kind TEXT NOT NULL,
    t0 INTEGER NOT NULL, t1 INTEGER NOT NULL, recording TEXT, seq INTEGER NOT NULL, size INTEGER NOT NULL,
    path TEXT NOT NULL, forwarded INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS pieces_time ON pieces (home_id, camera, kind, t0);
CREATE INDEX IF NOT EXISTS pieces_recording ON pieces (home_id, camera, recording, seq);
CREATE INDEX IF NOT EXISTS pieces_forward ON pieces (forwarded, t0);
CREATE TABLE IF NOT EXISTS recordings (
    home_id TEXT NOT NULL, camera TEXT NOT NULL, id TEXT NOT NULL, rev INTEGER NOT NULL,
    start INTEGER NOT NULL, end INTEGER NOT NULL, json TEXT NOT NULL, PRIMARY KEY (home_id, camera, id)
);
CREATE INDEX IF NOT EXISTS recordings_time ON recordings (home_id, camera, start);
CREATE TABLE IF NOT EXISTS cameras (
    home_id TEXT NOT NULL, id TEXT NOT NULL, name TEXT NOT NULL, settings TEXT NOT NULL,
    seen INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (home_id, id)
);
CREATE TABLE IF NOT EXISTS kv (key TEXT PRIMARY KEY, value TEXT NOT NULL);
