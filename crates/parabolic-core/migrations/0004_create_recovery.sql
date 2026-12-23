CREATE TABLE recovery (
    id INTEGER PRIMARY KEY NOT NULL,
    entry TEXT NOT NULL,
    credential_required INTEGER NOT NULL DEFAULT 0
);
