CREATE TABLE collection_remote (
    collection TEXT PRIMARY KEY NOT NULL REFERENCES collection(id),
    version INTEGER NOT NULL
);
CREATE TABLE collection_outbox (
    collection TEXT PRIMARY KEY NOT NULL REFERENCES collection(id),
    base TEXT NOT NULL,
    token TEXT NOT NULL,
    conflict TEXT
);
CREATE TABLE import_result (
    singleton INTEGER PRIMARY KEY CHECK(singleton=1),
    imported INTEGER NOT NULL
);
INSERT INTO import_result
    SELECT 1, (SELECT count(*) FROM zotero_record)
    WHERE EXISTS(SELECT 1 FROM zotero_import WHERE completed=1);
