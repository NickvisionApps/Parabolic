CREATE TABLE credentials (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    url TEXT NOT NULL DEFAULT '',
    username TEXT NOT NULL DEFAULT '',
    icon TEXT NOT NULL DEFAULT '',
    note TEXT NOT NULL DEFAULT '',
    created_on INTEGER NOT NULL,
    modified_on INTEGER NOT NULL
);
