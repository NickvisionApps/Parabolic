CREATE TABLE history (
    url TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL DEFAULT '',
    path TEXT NOT NULL DEFAULT '',
    downloaded_on INTEGER NOT NULL
);
