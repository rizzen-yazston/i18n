--
-- File generated with SQLiteStudio v3.4.4 on Fri Dec 13 19:20:27 2024
--
-- Text encoding used: UTF-8
--
PRAGMA foreign_keys = off;
BEGIN TRANSACTION;

-- Table: collection
CREATE TABLE IF NOT EXISTS collection (rowID INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, identifier TEXT UNIQUE NOT NULL, languageTag TEXT REFERENCES language (tag) ON DELETE RESTRICT ON UPDATE NO ACTION NOT NULL, comment TEXT, added TEXT NOT NULL) STRICT;

-- Table: contributor
CREATE TABLE IF NOT EXISTS contributor (rowID INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, collection TEXT NOT NULL REFERENCES collection (identifier) ON DELETE RESTRICT ON UPDATE NO ACTION, languageTag TEXT NOT NULL REFERENCES language (tag) ON DELETE RESTRICT ON UPDATE NO ACTION, contributor TEXT NOT NULL, substituteFor TEXT, comment TEXT, verified TEXT, UNIQUE (collection, languageTag, contributor)) STRICT;

-- Table: language
CREATE TABLE IF NOT EXISTS language (rowID INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, tag TEXT UNIQUE NOT NULL, englishName TEXT, added TEXT NOT NULL) STRICT;

-- Table: languageData
CREATE TABLE IF NOT EXISTS languageData (rowID INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, collection TEXT NOT NULL REFERENCES collection (identifier) ON DELETE RESTRICT ON UPDATE NO ACTION, languageTag TEXT NOT NULL REFERENCES language (tag) ON DELETE RESTRICT ON UPDATE NO ACTION, count INTEGER NOT NULL, ratio REAL NOT NULL, UNIQUE (collection, languageTag)) STRICT;

-- Table: metadata
CREATE TABLE IF NOT EXISTS metadata (rowID INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, collection TEXT NOT NULL REFERENCES collection (identifier) ON DELETE RESTRICT ON UPDATE NO ACTION, key TEXT NOT NULL, value TEXT NOT NULL, comment TEXT, verified TEXT, UNIQUE (collection, key)) STRICT;

-- Table: pattern
CREATE TABLE IF NOT EXISTS pattern (rowID INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, collection TEXT NOT NULL REFERENCES collection (identifier) ON DELETE RESTRICT ON UPDATE NO ACTION, identifier TEXT NOT NULL, languageTag TEXT NOT NULL REFERENCES language (tag) ON DELETE RESTRICT ON UPDATE NO ACTION, string TEXT NOT NULL, comment TEXT, verified TEXT, CONSTRAINT u_IdentierLanguage UNIQUE (collection, identifier, languageTag)) STRICT;

COMMIT TRANSACTION;
PRAGMA foreign_keys = on;
