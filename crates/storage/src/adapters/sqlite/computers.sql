-- What other computers of the home need.
-- (a column named `key`, as in every home's index)
-- noqa: disable=RF04
CREATE TABLE IF NOT EXISTS changed (
    key TEXT PRIMARY KEY, at INTEGER NOT NULL, gone INTEGER NOT NULL, n INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS changed_n ON changed (n);
CREATE TABLE IF NOT EXISTS computers (id TEXT PRIMARY KEY);
CREATE TABLE IF NOT EXISTS to_computer (
    n INTEGER PRIMARY KEY AUTOINCREMENT, computer TEXT NOT NULL, hash TEXT NOT NULL, UNIQUE (computer, hash)
);
CREATE INDEX IF NOT EXISTS to_computer_next ON to_computer (computer, n);
CREATE INDEX IF NOT EXISTS to_computer_hash ON to_computer (hash);
