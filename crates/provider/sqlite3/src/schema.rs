// This file is part of `i18n_provider_sqlite3-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_provider_sqlite3-rizzen-yazston` crate.

#![allow(unexpected_cfgs)]

use std::collections::HashMap;

use crate::SchemaError;
use phf::phf_map;
use rusqlite::{Connection, types::Type as StorageType};

#[cfg(feature = "log")]
use log::{debug, error, trace};

/// The latest schema version to use when creating new databases or converting
/// existing databases to this version.
pub const LATEST_SCHEMA_VERSION: &str = "1.0";

/// The schema definitions for various supported schema versions.
pub const SCHEMAS: phf::Map<
    &'static str,
    phf::Map<&'static str, phf::Map<&'static str, ColumnDefinition>>,
> = phf_map! {
    "1.0" => phf_map! {
        "collection" => phf_map! {
            "rowID" => ColumnDefinition {
                storage: StorageType::Integer,
                not_null: true,
                pk: true,
                default: DefaultValue::Null,
            },
            "identifier" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "languageTag" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "comment" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: false,
                pk: false,
                default: DefaultValue::Null,
            },
            "added" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
        },
        "collectionData" => phf_map! {
            "rowID" => ColumnDefinition {
                storage: StorageType::Integer,
                not_null: true,
                pk: true,
                default: DefaultValue::Null,
            },
            "collection" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "languageTag" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "contributor" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
        },
        "contributor" => phf_map! {
            "rowID" => ColumnDefinition {
                storage: StorageType::Integer,
                not_null: true,
                pk: true,
                default: DefaultValue::Null,
            },
            "collection" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "languageTag" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "contributor" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "substituteFor" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: false,
                pk: false,
                default: DefaultValue::Null,
            },
            "comment" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: false,
                pk: false,
                default: DefaultValue::Null,
            },
            "verified" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: false,
                pk: false,
                default: DefaultValue::Null,
            },
        },
        "language" => phf_map! {
            "rowID" => ColumnDefinition {
                storage: StorageType::Integer,
                not_null: true,
                pk: true,
                default: DefaultValue::Null,
            },
            "tag" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "englishName" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: false,
                pk: false,
                default: DefaultValue::Null,
            },
            "added" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
        },
        "languageData" => phf_map! {
            "rowID" => ColumnDefinition {
                storage: StorageType::Integer,
                not_null: true,
                pk: true,
                default: DefaultValue::Null,
            },
            "collection" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "languageTag" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "ratio" => ColumnDefinition {
                storage: StorageType::Real,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "contributor" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
        },
        "metadata" => phf_map! {
            "rowID" => ColumnDefinition {
                storage: StorageType::Integer,
                not_null: true,
                pk: true,
                default: DefaultValue::Null,
            },
            "collection" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "key" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "value" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "comment" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: false,
                pk: false,
                default: DefaultValue::Null,
            },
            "verified" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: false,
                pk: false,
                default: DefaultValue::Null,
            },
        },
        "message" => phf_map! {
            "rowID" => ColumnDefinition {
                storage: StorageType::Integer,
                not_null: true,
                pk: true,
                default: DefaultValue::Null,
            },
            "collection" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "identifier" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "languageTag" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "string" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: true,
                pk: false,
                default: DefaultValue::Null,
            },
            "comment" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: false,
                pk: false,
                default: DefaultValue::Null,
            },
            "verified" => ColumnDefinition {
                storage: StorageType::Text,
                not_null: false,
                pk: false,
                default: DefaultValue::Null,
            },
        },
    }
};

/// Column information to use for verifying the database schema.
///
/// storage: The storage type used for the column.
/// not_null: When `true`, the value can't be a `Null` value.
/// pk: When `true`, the column is the table's primary key.
/// default: When using a `Null` value in insert queries, use the default value.
pub struct ColumnDefinition<'a> {
    pub storage: StorageType,
    pub not_null: bool,
    pub pk: bool,
    pub default: DefaultValue<'a>,
}

/// Column default value.
///
/// Columns that allow `Null` values may contain the `Null` variant.
#[allow(dead_code)]
pub enum DefaultValue<'a> {
    Blob(&'a [u8]),
    Integer(isize),
    Real(f64),
    Text(&'a str),
    Null,
}

impl<'a> DefaultValue<'a> {
    /// Create owned copy of the default value.
    pub fn to_owned(&self) -> ColumnValue {
        match self {
            Self::Blob(value) => ColumnValue::Blob(value.to_vec()),
            Self::Integer(value) => ColumnValue::Integer(*value),
            Self::Real(value) => ColumnValue::Real(*value),
            Self::Text(value) => ColumnValue::Text(value.to_string()),
            Self::Null => ColumnValue::Null,
        }
    }
}

/// Retrieved column definition data from database schema.
///
/// storage: The storage type used for the column.
/// not_null: When `true`, the value can't be a `Null` value.
/// pk: When `true`, the column is the table's primary key.
/// default: When using a `Null` value in insert queries, use the default value.
pub struct ColumnData {
    storage: StorageType,
    not_null: bool,
    pk: bool,
    default: ColumnValue,
}

/// Holds the column's value.
///
/// Columns that allow `Null` values may contain the `Null` variant.
///
/// For large integers such as `usize`, `u64`, `u128` and `i128`, use the `Blob`
/// variant to store the value, as SQLite3 supports integer sizes up to `i64`
/// (`isize`).
///
/// Another way to handle `u64` values is to cast the value to `i64` using
/// `u64::cast_signed()` before inserting values into the table, and use
/// `i64::cast_unsigned()` on the retrieved value to obtain the `u64` value.
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
pub enum ColumnValue {
    Blob(Vec<u8>),
    Integer(isize),
    Real(f64),
    Text(String),
    Null, // Columns that allow `Null`, may have this variant as a column value.
}

/// Verify the database schema. Returns the schema version if verification is
/// successful.
pub fn verify_schema(connection: &Connection) -> Result<String, SchemaError> {
    let mut schema_version = String::new();
    let mut table_list = Vec::new();
    let mut metadata = false;
    {
        let mut statement = connection.prepare_cached(&query_tables())?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let name: String = row.get(0)?;
            if name.as_str() == "metadata" {
                metadata = true;
            }
            table_list.push(name);
        }
    }
    if !metadata {
        return Err(SchemaError::MissingTable("metadata".to_string()));
    }
    {
        let mut statement = connection.prepare_cached(&query_schema_version())?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            schema_version = row.get(0)?;
        }

        #[cfg(feature = "log")]
        trace!("schema_version {:?}", schema_version);
    }
    let Some(schema) = SCHEMAS.get(schema_version.as_str()) else {
        return Err(SchemaError::Version(
            connection.path().unwrap().to_string(),
            schema_version,
        ));
    };
    for schema_table in schema {
        let mut found = false;
        for entry in &table_list {
            if *schema_table.0 == entry.as_str() {
                found = true;
                break;
            }
        }
        if !found {
            return Err(SchemaError::MissingTable(schema_table.0.to_string()));
        }
        let mut column_list = HashMap::<String, ColumnData>::new();
        {
            let mut statement =
                connection.prepare_cached(&query_table_information(schema_table.0))?;
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                // The cid (isize) is at index 0 of row
                let name: String = row.get(1)?;
                let not_null: bool = row.get(3)?;
                let pk: bool = row.get(5)?;
                let storage: String = row.get(2)?;
                let storage_type = match storage.as_str() {
                    "INTEGER" => StorageType::Integer,
                    "REAL" => StorageType::Real,
                    "TEXT" => StorageType::Text,
                    "BLOB" => StorageType::Blob,
                    _ => return Err(SchemaError::ColumnType(schema_table.0.to_string(), name)),
                };
                let default = match storage_type {
                    StorageType::Integer => match row.get(4)? {
                        Some(value) => ColumnValue::Integer(value),
                        None => ColumnValue::Null,
                    },
                    StorageType::Real => match row.get(4)? {
                        Some(value) => ColumnValue::Real(value),
                        None => ColumnValue::Null,
                    },
                    StorageType::Text => match row.get(4)? {
                        Some(value) => ColumnValue::Text(value),
                        None => ColumnValue::Null,
                    },
                    StorageType::Blob => match row.get(4)? {
                        Some(value) => ColumnValue::Blob(value),
                        None => ColumnValue::Null,
                    },
                    StorageType::Null => ColumnValue::Null, // Never reached.
                };
                column_list.insert(
                    name,
                    ColumnData {
                        storage: storage_type,
                        not_null,
                        pk,
                        default,
                    },
                );
            }
        }
        for schema_column in schema_table.1 {
            let mut _column = None;
            for entry in &column_list {
                if *schema_column.0 == entry.0.as_str() {
                    _column = Some(entry.1);
                    break;
                }
            }
            let Some(column) = _column else {
                return Err(SchemaError::MissingColumn(
                    schema_table.0.to_string(),
                    schema_column.0.to_string(),
                ));
            };
            if schema_column.1.storage != column.storage {
                return Err(SchemaError::ColumnProperty(
                    schema_table.0.to_string(),
                    schema_column.0.to_string(),
                    schema_column.1.storage.to_string(),
                ));
            }
            if schema_column.1.not_null != column.not_null {
                return Err(SchemaError::ColumnProperty(
                    schema_table.0.to_string(),
                    schema_column.0.to_string(),
                    match schema_column.1.not_null {
                        true => "NOT NULL",
                        _ => "NULL",
                    }
                    .to_string(),
                ));
            }
            if schema_column.1.pk != column.pk {
                return Err(SchemaError::ColumnProperty(
                    schema_table.0.to_string(),
                    schema_column.0.to_string(),
                    match schema_column.1.pk {
                        true => "PRIMARY KEY",
                        _ => "",
                    }
                    .to_string(),
                ));
            }
            match schema_column.1.default {
                DefaultValue::Null => match column.default {
                    ColumnValue::Null => {}
                    _ => {
                        return Err(SchemaError::ColumnMismatch(
                            schema_table.0.to_string(),
                            schema_column.0.to_string(),
                        ));
                    }
                },
                DefaultValue::Blob(schema_value) => match &column.default {
                    ColumnValue::Blob(value) => {
                        if schema_value != value {
                            return Err(SchemaError::ColumnDefault(
                                schema_table.0.to_string(),
                                schema_column.0.to_string(),
                                "Check blob value".to_string(),
                            ));
                        }
                    }
                    _ => {
                        return Err(SchemaError::ColumnMismatch(
                            schema_table.0.to_string(),
                            schema_column.0.to_string(),
                        ));
                    }
                },
                DefaultValue::Integer(schema_value) => match column.default {
                    ColumnValue::Integer(value) => {
                        if schema_value != value {
                            return Err(SchemaError::ColumnDefault(
                                schema_table.0.to_string(),
                                schema_column.0.to_string(),
                                schema_value.to_string(),
                            ));
                        }
                    }
                    _ => {
                        return Err(SchemaError::ColumnMismatch(
                            schema_table.0.to_string(),
                            schema_column.0.to_string(),
                        ));
                    }
                },
                DefaultValue::Real(schema_value) => match column.default {
                    ColumnValue::Real(value) => {
                        if schema_value != value {
                            return Err(SchemaError::ColumnDefault(
                                schema_table.0.to_string(),
                                schema_column.0.to_string(),
                                schema_value.to_string(),
                            ));
                        }
                    }
                    _ => {
                        return Err(SchemaError::ColumnMismatch(
                            schema_table.0.to_string(),
                            schema_column.0.to_string(),
                        ));
                    }
                },
                DefaultValue::Text(schema_value) => match &column.default {
                    ColumnValue::Text(value) => {
                        if schema_value != value {
                            return Err(SchemaError::ColumnDefault(
                                schema_table.0.to_string(),
                                schema_column.0.to_string(),
                                schema_value.to_string(),
                            ));
                        }
                    }
                    _ => {
                        return Err(SchemaError::ColumnMismatch(
                            schema_table.0.to_string(),
                            schema_column.0.to_string(),
                        ));
                    }
                },
            }
        }
    }
    Ok(schema_version)
}

// Created these functions to avoid code duplicates of getting around a known
// incorrect Rust parsing error where preceding statements with the attribute
// "#[cfg(not(feature="sync"))]" inside `if` branch. The GitHub issues related
// to this incorrect Rust parsing error are still open.
//
// Some query statements do not require a schema version because they are
// generic.

/// Obtain the list of tables.
pub fn query_tables() -> String {
    "SELECT name FROM pragma_table_list;".to_string()
}

/// Obtain the schema version stored in the `metadata` table.
pub fn query_schema_version() -> String {
    "SELECT value FROM metadata WHERE key = 'schema_version'".to_string()
}

/// Obtain the repository language stored in the `metadata` table.
pub fn query_repository_language() -> String {
    "SELECT value FROM metadata WHERE key = 'language_tag'".to_string()
}

/// Obtain table information.
pub fn query_table_information(table: &str) -> String {
    format!("SELECT * FROM pragma_table_info('{}');", table).to_string()
}

// Internal structs, enum, and functions

// Created these functions to avoid code duplicates of getting around a known
// incorrect Rust parsing error where preceding statements with the attribute
// "#[cfg(not(feature="sync"))]" inside `if` branch. The GitHub issues related
// to this incorrect Rust parsing error are still open.
//
// Supports schema version for future updates.
//
// These are the provider's specific select query statements.

/// Select string(s) from `message` table.
pub(crate) fn query_select_message(
    schema_version: &str,
    only_one: bool,
    exact: bool,
) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => {
            let mut query = "SELECT string, languageTag FROM message WHERE identifier = \
            ?1 AND languageTag"
                .to_string();
            if exact {
                query.push_str("= ?2")
            } else {
                query.push_str(" LIKE ?2")
            }
            query.push_str(" AND collection = ?3");
            if only_one {
                query.push_str(" LIMIT 1")
            }
            Ok(query)
        }
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Select languages from `contributor` table.
pub(crate) fn query_select_languages(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => {
            Ok("SELECT DISTINCT languageTag FROM contributor WHERE collection = ?1".to_string())
        }
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Select languages for specific identifier from the `pattern` table.
pub(crate) fn query_select_identifier_languages(
    schema_version: &str,
) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok(
            "SELECT languageTag FROM message WHERE identifier = ?1 AND collection = ?2".to_string(),
        ),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Select contributors from the `contributor` table.
pub(crate) fn query_select_contributors(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok(
            "SELECT DISTINCT contributor FROM contributor WHERE languageTag = ?1 AND collection = ?2"
                .to_string()
        ),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Count number of rows for language and collection from `pattern` table.
pub(crate) fn query_select_count(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok(
            "SELECT count( * ) FROM message WHERE languageTag = ?1 AND collection = ?2".to_string(),
        ),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Select the default language for collection from the `collection` table.
pub(crate) fn query_select_collection_language(
    schema_version: &str,
) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok("SELECT languageTag FROM collection WHERE identifier = ?1".to_string()),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Select entire rows from the table `languageData`.
pub(crate) fn query_select_language_data(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok("SELECT * FROM languageData".to_string()),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Select entire rows from the table `collectionData`.
pub(crate) fn query_select_collection_data(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok("SELECT * FROM collectionData".to_string()),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}

/// Select language tags from the table `language`.
pub(crate) fn query_select_language_tag(schema_version: &str) -> Result<String, SchemaError> {
    match schema_version {
        "1.0" => Ok("SELECT tag FROM language".to_string()),
        &_ => Err(SchemaError::UnknownVersion(schema_version.to_string())),
    }
}
