CREATE TABLE zotero_import (
    singleton INTEGER PRIMARY KEY CHECK(singleton=1),
    account INTEGER NOT NULL,
    completed INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE zotero_page (
    resource TEXT NOT NULL, offset INTEGER NOT NULL, version INTEGER NOT NULL,
    total INTEGER NOT NULL, body TEXT NOT NULL, PRIMARY KEY(resource,offset)
);
CREATE TABLE zotero_issue (position INTEGER PRIMARY KEY, source TEXT NOT NULL, reason TEXT NOT NULL);
CREATE TABLE zotero_record (id TEXT PRIMARY KEY REFERENCES publication, body TEXT NOT NULL);
PRAGMA user_version=2;
