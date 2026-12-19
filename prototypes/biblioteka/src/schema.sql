CREATE TABLE collection(id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, parent TEXT REFERENCES collection);
CREATE TABLE publication(id TEXT PRIMARY KEY NOT NULL, title TEXT NOT NULL, year TEXT NOT NULL, kind TEXT NOT NULL, added TEXT NOT NULL);
CREATE TABLE membership(publication TEXT REFERENCES publication NOT NULL, collection TEXT REFERENCES collection NOT NULL, PRIMARY KEY(publication, collection));
CREATE TABLE detail(publication TEXT REFERENCES publication NOT NULL, position INTEGER NOT NULL, label TEXT NOT NULL, value TEXT NOT NULL, PRIMARY KEY(publication,position));
PRAGMA user_version=1;
