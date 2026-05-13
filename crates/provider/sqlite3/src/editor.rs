// This file is part of `i18n_provider_sqlite3-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_provider_sqlite3-rizzen-yazston` crate.

#![allow(unexpected_cfgs)]

use crate::SchemaError;

#[cfg(feature = "log")]
use log::{debug, error, trace};

// Making these query statements available to localisation editors, ensuring
// they are correct for the specified schema version.
//
// Created these functions to avoid code duplicates of getting around a known
// incorrect Rust parsing error where preceding statements with the attribute
// "#[cfg(not(feature="sync"))]" inside the `if` branch. The GitHub issues
// related to this incorrect Rust parsing error are still open.
//
// Some query statements do not require a schema version because they are
// generic.

// Database schema - These query statements are usually not cached.

/// Creates the tables for the database.
///
/// Note: Must use `execute_batch()` method.
pub fn query_create_database(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok("PRAGMA foreign_keys = off;
            BEGIN TRANSACTION;
            CREATE TABLE IF NOT EXISTS collection (rowID INTEGER PRIMARY KEY AUTOINCREMENT \
            NOT NULL, identifier TEXT UNIQUE NOT NULL, languageTag TEXT REFERENCES language \
            (tag) ON DELETE RESTRICT ON UPDATE NO ACTION NOT NULL, comment TEXT, added TEXT \
            NOT NULL) STRICT;
            CREATE TABLE IF NOT EXISTS collectionData (rowID INTEGER PRIMARY KEY AUTOINCREMENT \
            NOT NULL, collection TEXT NOT NULL ON DELETE \
            RESTRICT ON UPDATE NO ACTION, languageTag TEXT NOT NULL \
            ON DELETE RESTRICT ON UPDATE NO ACTION, count INTEGER NOT NULL, \
            contributor TEXT NOT NULL, UNIQUE (collection)) STRICT;
            CREATE TABLE IF NOT EXISTS contributor (rowID INTEGER PRIMARY KEY AUTOINCREMENT \
            NOT NULL, collection TEXT NOT NULL REFERENCES collection (identifier) ON DELETE \
            RESTRICT ON UPDATE NO ACTION, languageTag TEXT NOT NULL REFERENCES language (tag) \
            ON DELETE RESTRICT ON UPDATE NO ACTION, contributor TEXT NOT NULL, substituteFor \
            TEXT, comment TEXT, verified TEXT, UNIQUE (collection, languageTag, contributor)) \
            STRICT;
            CREATE TABLE IF NOT EXISTS language (rowID INTEGER PRIMARY KEY AUTOINCREMENT NOT \
            NULL, tag TEXT UNIQUE NOT NULL, englishName TEXT, added TEXT NOT NULL) STRICT;
            CREATE TABLE IF NOT EXISTS languageData (rowID INTEGER PRIMARY KEY AUTOINCREMENT \
            NOT NULL, collection TEXT NOT NULL ON DELETE \
            RESTRICT ON UPDATE NO ACTION, languageTag TEXT NOT NULL \
            ON DELETE RESTRICT ON UPDATE NO ACTION, count INTEGER NOT NULL, ratio REAL NOT \
            NULL, contributor TEXT NOT NULL, UNIQUE (collection, languageTag)) STRICT;
            CREATE TABLE IF NOT EXISTS metadata (rowID INTEGER PRIMARY KEY AUTOINCREMENT NOT \
            NULL, collection TEXT NOT NULL REFERENCES collection (rowID) ON DELETE RESTRICT \
            ON UPDATE NO ACTION, key TEXT NOT NULL, value TEXT NOT NULL, comment TEXT, \
            verified TEXT, UNIQUE (collection, key)) STRICT;
            CREATE TABLE IF NOT EXISTS message (rowID INTEGER PRIMARY KEY AUTOINCREMENT NOT \
            NULL, collection TEXT NOT NULL REFERENCES collection (identifier) ON DELETE \
            RESTRICT ON UPDATE NO ACTION, identifier TEXT NOT NULL, languageTag TEXT NOT NULL \
            REFERENCES language (tag) ON DELETE RESTRICT ON UPDATE NO ACTION, string TEXT NOT \
            NULL, comment TEXT, verified TEXT, CONSTRAINT u_IdentierLanguage UNIQUE (\
            collection, identifier, languageTag)) STRICT;
            COMMIT TRANSACTION;
            PRAGMA foreign_keys = on;"
            .to_string()),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

// Insert query statements (usually cached prepared statements).

/// Inserts row into the `collection` table.
pub fn query_insert_collection(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok(
            "INSERT INTO collection (identifier, languageTag, comment, added) = \
        VALUES(?1, ?2, ?3, ?4)"
                .to_string(),
        ),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Inserts row into the `contributor` table.
pub fn query_insert_contributor(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok(
            "INSERT INTO contributor (collection, languageTag, contributor, substituteFor, \
            comment, verified) = VALUES(?1, ?2, ?3, ?4, ?5, ?6)"
                .to_string(),
        ),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Inserts row into the `language` table.
pub fn query_insert_language(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => {
            Ok("INSERT INTO language (tag, englishName, added) = VALUES(?1, ?2, ?3)".to_string())
        }
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Inserts row into the `languageData` table.
pub fn query_insert_language_data(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok(
            "INSERT INTO languageData (collection, languageTag, count, ratio) = \
        VALUES(?1, ?2, ?3, ?4)"
                .to_string(),
        ),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Inserts row into the `metadata` table.
pub fn query_insert_metadata(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok(
            "INSERT INTO metadata (collection, key, value, comment, verified) = \
        VALUES(?1, ?2, ?3, ?4, ?5)"
                .to_string(),
        ),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Inserts row into the `message` table.
pub fn query_insert_message(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok(
            "INSERT INTO message (collection, identifier, languageTag, string, \
            comment, verified) VALUES(?1, ?2, ?3, ?4, ?5, ?6)"
                .to_string(),
        ),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

// Update query statements (usually cached prepared statements).

/// Update row in the `collection` table.
pub fn query_update_collection(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok(
            "UPDATE collection SET identifier = ?1, languageTag = ?2, comment = ?3, /
        added = ?4 WHERE rowID = ?5"
                .to_string(),
        ),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Update row in the `contributor` table.
pub fn query_update_contributor(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok(
            "UPDATE contributor SET collection = ?1, languageTag = ?2, contributor = ?3, \
        substituteFor = ?4, comment = ?5, verified = ?6 WHERE rowID = ?7"
                .to_string(),
        ),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Update row in the `language` table.
pub fn query_update_language(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok(
            "UPDATE language SET tag = ?1, englishName = ?2, added = ?3 WHERE rowID = ?4"
                .to_string(),
        ),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Update row in the `languageData` table.
pub fn query_update_language_data(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok(
            "UPDATE languageData SET collection = ?1, languageTag = ?2, count = ?3, \
        ratio = ?4 WHERE rowID = ?5"
                .to_string(),
        ),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Update row in the `metadata` table.
pub fn query_update_metadata(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok(
            "UPDATE metadata SET collection = ?1, key = ?2, value = ?3, comment = ?4, \
        verified = ?5 WHERE rowID = ?6"
                .to_string(),
        ),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Update row in the `message` table.
pub fn query_update_message(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok(
            "UPDATE message SET collection = ?1, identifier = ?2, languageTag = ?3, \
            string = ?4, comment = ?5, verified = ?6 WHERE rowID = ?7"
                .to_string(),
        ),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

// Select query statements (usually cached prepared statements).

/// Select entire rows of the table `collection`.
pub fn query_select_entire_row_collection(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok("SELECT * FROM collection".to_string()),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Select entire rows of the table `contributor` for specified collection and language tag.
pub fn query_select_entire_row_contributor(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => {
            Ok("SELECT * FROM contributor WHERE collection = ?1 AND languageTag = ?2".to_string())
        }
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Select entire rows of the table `language`.
pub fn query_select_entire_row_language(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok("SELECT * FROM language".to_string()),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Select entire rows of the table `languageData` for specified collection and language tag.
pub fn query_select_entire_row_language_data(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => {
            Ok("SELECT * FROM languageData WHERE collection = ?1 AND languageTag = ?2".to_string())
        }
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Select entire rows of the table `collectionData` for specified collection.
pub fn query_select_entire_row_collection_data(
    schema_version: &str,
) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok("SELECT * FROM collectionData WHERE collection = ?1".to_string()),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Select entire rows of the table `metadata` for specified collection.
pub fn query_select_entire_row_metadata(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok("SELECT * FROM metadata WHERE collection = ?1".to_string()),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Select entire rows of the table `message` for specified collection and language tag.
pub fn query_select_entire_row_message(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok("SELECT * FROM message WHERE collection = ?1 AND languageTag = ?2".to_string()),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

// Delete query statements (usually cached prepared statements).

/// Delete specified row from the given table.
pub fn query_delete_row() -> String {
    "DELETE FROM ?1 where rowID = ?2".to_string()
}
