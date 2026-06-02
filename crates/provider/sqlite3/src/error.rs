// This file is part of `i18n_provider_sqlite3-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_provider_sqlite3-rizzen-yazston` crate.

#[cfg(doc)]
use crate::LocalisationProviderSqlite3;

use core::fmt::{Display, Formatter, Result};
use i18n_core::{LanguageTagRegistryError, LocalisationData, LocalisationTrait, PlaceholderValue};
use i18n_provider::{ProviderError, ProviderErrorTrait};
use rusqlite::Error as Sqlite3Error;
use std::{
    collections::HashMap,
    error::Error, // Experimental in `core` crate.
    io::Error as IoError,
    path::PathBuf,
};

#[cfg(not(feature = "sync"))]
use std::rc::Rc as RefCount;

#[cfg(feature = "sync")]
#[cfg(target_has_atomic = "ptr")]
use std::sync::Arc as RefCount;

/// The `ProviderSqlite3Error` type for [`LocalisationProviderSqlite3`].
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ProviderSqlite3Error {
    /// Wraps the file system [`IoError`].
    Io(RefCount<IoError>),

    /// Wraps the Sqlite3 error [`Sqlite3Error`].
    Sqlite3(RefCount<Sqlite3Error>),

    /// Indicates the provided path is not a directory.
    NotDirectory(PathBuf),

    /// Indicates no SQLite3 was found in the directory.
    NoSqlite3Files(PathBuf),

    /// Supposed to be infallible, yet may return an error.
    PathConversion,

    /// Indicates the path does not exist.
    NotExists(PathBuf),

    /// Indicates the schema of the SQLite3 file is invalid.
    Schema(SchemaError),

    /// Wraps the `LanguageTagRegistry` [`LanguageTagRegistryError`].
    LanguageTagRegistry(LanguageTagRegistryError),

    /// Indicates the provided path does not contain the `__all_in_one__.sqlite3`
    /// file.
    MissingAIO(PathBuf),

    /// The 'metadata' table is missing the key 'language' in all the SQLite3 files.
    MissingLanguageKey(PathBuf),

    /// Indicates the collection is missing in the repository.
    ///
    /// Parameter is __collection__.
    Collection(String),

    /// Indicates the language tag is missing in the repository.
    ///
    /// Parameter is __language__.
    LanguageTag(String),

    /// Indicates the language tag for the collection is missing in the repository.
    ///
    /// Parameters are __collection__ and __language__.
    CollectionLanguageTag(String, String),

    /// Indicates the collection is missing in the table `collectionData`, while
    /// existing in the table `languageData`.
    ///
    /// Parameter is __collection__.
    MissingCollection(String),
}

impl ProviderErrorTrait for ProviderSqlite3Error {}

impl LocalisationTrait for ProviderSqlite3Error {
    fn localisation_data(&self) -> LocalisationData {
        let type_string = PlaceholderValue::String("ProviderSqlite3Error".to_string());
        match self {
            ProviderSqlite3Error::Io(error) => {
                // Currently no localisation is available for this error type: IoError.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Io".to_string()),
                );
                values.insert(
                    "error".to_string(),
                    PlaceholderValue::String(error.to_string()),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum_embedded".to_string(),
                    values: Some(values),
                }
            }
            ProviderSqlite3Error::Sqlite3(error) => {
                // Currently no localisation is available for this error type: Sqlite3Error.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Sqlite3".to_string()),
                );
                values.insert(
                    "error".to_string(),
                    PlaceholderValue::String(error.to_string()),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum_embedded".to_string(),
                    values: Some(values),
                }
            }
            ProviderSqlite3Error::NotDirectory(path) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "path".to_string(),
                    PlaceholderValue::String(path.display().to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "path_not_directory".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("NotDirectory".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            ProviderSqlite3Error::NoSqlite3Files(path) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "path".to_string(),
                    PlaceholderValue::String(path.display().to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "no_sqlite3".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("NoSqlite3Files".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            ProviderSqlite3Error::PathConversion => {
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "path_conversion".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("PathConversion".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            ProviderSqlite3Error::NotExists(path) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "path".to_string(),
                    PlaceholderValue::String(path.display().to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "path_not_exist".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("NotExists".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            ProviderSqlite3Error::Schema(error) => {
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Schema".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(error.localisation_data()),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            ProviderSqlite3Error::LanguageTagRegistry(error) => {
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("LanguageTagRegistry".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(error.localisation_data()),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            ProviderSqlite3Error::MissingAIO(path) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "path".to_string(),
                    PlaceholderValue::String(path.display().to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "missing_aio".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("MissingAIO".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            ProviderSqlite3Error::MissingLanguageKey(path) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "path".to_string(),
                    PlaceholderValue::String(path.display().to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "missing_language".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("MissingLanguageKey".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            ProviderSqlite3Error::Collection(collection) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "collection".to_string(),
                    PlaceholderValue::String(collection.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "collection".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Collection".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            ProviderSqlite3Error::LanguageTag(tag) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert("tag".to_string(), PlaceholderValue::String(tag.to_string()));
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "language_tag".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("LanguageTag".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            ProviderSqlite3Error::CollectionLanguageTag(collection, tag) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert("tag".to_string(), PlaceholderValue::String(tag.to_string()));
                message_values.insert(
                    "collection".to_string(),
                    PlaceholderValue::String(collection.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "collection_language_tag".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("CollectionLanguageTag".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            ProviderSqlite3Error::MissingCollection(collection) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "collection".to_string(),
                    PlaceholderValue::String(collection.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "missing_collection".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("MissingCollection".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
        }
    }
}

impl Display for ProviderSqlite3Error {
    fn fmt(&self, formatter: &mut Formatter) -> Result {
        match *self {
            ProviderSqlite3Error::Io(ref error) => {
                write!(formatter, "ProviderSqlite3Error::Io: [{}].", error)
            }
            ProviderSqlite3Error::Sqlite3(ref error) => {
                write!(formatter, "ProviderSqlite3Error::Sqlite3: [{}].", error)
            }
            ProviderSqlite3Error::NotDirectory(ref path) => write!(
                formatter,
                "ProviderSqlite3Error::NotDirectory: Provided path ‘{}’ is not a directory.",
                path.display()
            ),
            ProviderSqlite3Error::NoSqlite3Files(ref path) => write!(
                formatter,
                "ProviderSqlite3Error::NoSqlite3Files: No ‘.sqlite3’ files was found in ‘{}’.",
                path.display()
            ),
            ProviderSqlite3Error::PathConversion => write!(
                formatter,
                "ProviderSqlite3Error::PathConversion: Conversion to PathBuf error."
            ),
            ProviderSqlite3Error::NotExists(ref path) => write!(
                formatter,
                "ProviderSqlite3Error::NotExists: Provided path ‘{}’ does not exist.",
                path.display()
            ),
            ProviderSqlite3Error::Schema(ref error) => {
                write!(formatter, "ProviderSqlite3Error::Schema: [{}].", error)
            }
            ProviderSqlite3Error::LanguageTagRegistry(ref error) => {
                write!(
                    formatter,
                    "ProviderSqlite3Error::LanguageRegistry: [{}].",
                    error
                )
            }
            ProviderSqlite3Error::MissingAIO(ref path) => write!(
                formatter,
                "ProviderSqlite3Error::MissingAIO: Provided path ‘{}’ does not contain the \
                required file __all_in_one__.sqlite3.",
                path.display()
            ),
            ProviderSqlite3Error::MissingLanguageKey(ref path) => write!(
                formatter,
                "ProviderSqlite3Error::MissingLanguageKey: All the Sqlite3 files found in the ‘{}’ is missing the key 'language' in the table 'metadata'.",
                path.display()
            ),
            ProviderSqlite3Error::Collection(ref collection) => write!(
                formatter,
                "ProviderSqlite3Error::Collection: The collection ‘{}’ is not found \
                in the repository.",
                collection
            ),
            ProviderSqlite3Error::LanguageTag(ref tag) => write!(
                formatter,
                "ProviderSqlite3Error::LanguageTag: The language tag ‘{}’ is not found \
                in the repository.",
                tag
            ),
            ProviderSqlite3Error::CollectionLanguageTag(ref collection, ref tag) => write!(
                formatter,
                "ProviderSqlite3Error::CollectionLanguageTag: The language tag ‘{}’ is not \
                found for the collection ‘{}’ in the repository.",
                tag, collection
            ),
            ProviderSqlite3Error::MissingCollection(ref collection) => write!(
                formatter,
                "ProviderSqlite3Error::MissingCollection: The collection ‘{}’ is not found \
                in the table ‘collectionData’, while existing in the table ‘languageData’.",
                collection
            ),
        }
    }
}

impl Error for ProviderSqlite3Error {}

impl From<IoError> for ProviderSqlite3Error {
    fn from(error: IoError) -> ProviderSqlite3Error {
        ProviderSqlite3Error::Io(RefCount::new(error))
    }
}

impl From<Sqlite3Error> for ProviderSqlite3Error {
    fn from(error: Sqlite3Error) -> ProviderSqlite3Error {
        ProviderSqlite3Error::Sqlite3(RefCount::new(error))
    }
}

impl From<SchemaError> for ProviderSqlite3Error {
    fn from(error: SchemaError) -> ProviderSqlite3Error {
        ProviderSqlite3Error::Schema(error)
    }
}

impl From<ProviderSqlite3Error> for ProviderError {
    fn from(error: ProviderSqlite3Error) -> ProviderError {
        ProviderError::Custom(RefCount::new(Box::new(error)))
    }
}

impl From<LanguageTagRegistryError> for ProviderSqlite3Error {
    fn from(error: LanguageTagRegistryError) -> ProviderSqlite3Error {
        ProviderSqlite3Error::LanguageTagRegistry(error)
    }
}

/// The `SchemaError` type for the schema errors.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum SchemaError {
    /// Wraps the SQLite3 error [`Sqlite3Error`].
    Sqlite3(RefCount<Sqlite3Error>),

    /// The database is missing the required table.
    ///
    /// Parameter is __table name__.
    MissingTable(String),

    /// The database is using the incorrect schema version.
    Version(String, String), // path, expected version

    /// The database is missing the schema version in the `metadata` table.
    ///
    /// Parameter is path.
    MissingVersion(String),

    /// Missing the required schema version.
    ///
    /// Parameter is version.
    UnknownVersion(String),

    /// Missing required column for a table.
    ///
    /// Parameters are __table name__ and __column name__.
    MissingColumn(String, String),

    /// Table column is missing a specific property.
    ///
    /// Parameters are __table name__, __column name__ and __property__.
    ColumnProperty(String, String, String),

    /// The default value of the table column is incorrect.
    ///
    /// Parameters are __table name__, __column name__ and __value__.
    ColumnDefault(String, String, String),

    /// The default value of the table column does not match the column type.
    ///
    /// Parameters are __table name__ and __column name__.
    ColumnMismatch(String, String),

    /// Unknown column type, possible new SQLite Storage Type.
    ///
    /// Parameters are __table name__ and __column name__.
    ColumnType(String, String),
}

impl LocalisationTrait for SchemaError {
    fn localisation_data(&self) -> LocalisationData {
        let type_string = PlaceholderValue::String("SchemaError".to_string());
        match self {
            SchemaError::Sqlite3(error) => {
                // Currently no localisation is available for this error type: Sqlite3Error.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Sqlite3".to_string()),
                );
                values.insert(
                    "error".to_string(),
                    PlaceholderValue::String(error.to_string()),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum_embedded".to_string(),
                    values: Some(values),
                }
            }
            SchemaError::MissingTable(name) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "name".to_string(),
                    PlaceholderValue::String(name.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "missing_table".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("MissingTable".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            SchemaError::Version(path, version) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert("path".to_string(), PlaceholderValue::String(path.clone()));
                message_values.insert(
                    "version".to_string(),
                    PlaceholderValue::String(version.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "schema_version".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Version".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            SchemaError::MissingVersion(path) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert("path".to_string(), PlaceholderValue::String(path.clone()));
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "schema_version_missing".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("MissingVersion".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            SchemaError::UnknownVersion(version) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "version".to_string(),
                    PlaceholderValue::String(version.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "schema_version_unknown".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("UnknownVersion".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            SchemaError::MissingColumn(table, column) => {
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert(
                    "table".to_string(),
                    PlaceholderValue::String(table.to_string()),
                );
                values.insert(
                    "column".to_string(),
                    PlaceholderValue::String(column.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "missing_column".to_string(),
                    values: Some(values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("MissingColumn".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            SchemaError::ColumnProperty(table, column, property) => {
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert(
                    "table".to_string(),
                    PlaceholderValue::String(table.to_string()),
                );
                values.insert(
                    "column".to_string(),
                    PlaceholderValue::String(column.to_string()),
                );
                values.insert(
                    "property".to_string(),
                    PlaceholderValue::String(property.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "column_property".to_string(),
                    values: Some(values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("ColumnProperty".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            SchemaError::ColumnDefault(table, column, default) => {
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert(
                    "table".to_string(),
                    PlaceholderValue::String(table.to_string()),
                );
                values.insert(
                    "column".to_string(),
                    PlaceholderValue::String(column.to_string()),
                );
                values.insert(
                    "default".to_string(),
                    PlaceholderValue::String(default.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "column_default".to_string(),
                    values: Some(values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("ColumnDefault".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            SchemaError::ColumnMismatch(table, column) => {
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert(
                    "table".to_string(),
                    PlaceholderValue::String(table.to_string()),
                );
                values.insert(
                    "column".to_string(),
                    PlaceholderValue::String(column.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "column_mismatch".to_string(),
                    values: Some(values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("ColumnMismatch".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            SchemaError::ColumnType(table, column) => {
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert(
                    "table".to_string(),
                    PlaceholderValue::String(table.to_string()),
                );
                values.insert(
                    "column".to_string(),
                    PlaceholderValue::String(column.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider_sqlite3".to_string(),
                    identifier: "column_type".to_string(),
                    values: Some(values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("ColumnType".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
        }
    }
}

impl Display for SchemaError {
    fn fmt(&self, formatter: &mut Formatter) -> Result {
        match *self {
            SchemaError::Sqlite3(ref error) => {
                write!(formatter, "SchemaError::Sqlite3: [{}].", error)
            }
            SchemaError::MissingTable(ref name) => {
                write!(formatter, "The database is missing table ‘{}’.", name)
            }
            SchemaError::Version(ref path, ref version) => write!(
                formatter,
                "SchemaError::Version: The Sqlite3 file ‘{}’ is using unsupported schema version ‘{}’.",
                path, version,
            ),
            SchemaError::MissingVersion(ref path) => write!(
                formatter,
                "SchemaError::MissingVersion: The Sqlite3 file ‘{}’ is missing the schema version entry in the \
                ‘metadata’ table.",
                path,
            ),
            SchemaError::UnknownVersion(ref version) => write!(
                formatter,
                "SchemaError::UnknownVersion: The requested schema version ‘{}’ is unknown.",
                version,
            ),
            SchemaError::MissingColumn(ref table, ref column) => write!(
                formatter,
                "The table ‘{}’ is missing column ‘{}’.",
                table, column
            ),
            SchemaError::ColumnProperty(ref table, ref column, ref property) => write!(
                formatter,
                "The column ‘{}’ of table ‘{}’ is missing property ‘{}’.",
                column, table, property
            ),
            SchemaError::ColumnDefault(ref table, ref column, ref default) => write!(
                formatter,
                "The column ‘{}’ of table ‘{}’ must have a default value of ‘{}’.",
                column, table, default
            ),
            SchemaError::ColumnMismatch(ref table, ref column) => write!(
                formatter,
                "Check `verify_schema()` as default value type does not match column type for \
                the column ‘{}’ of table ‘{}’.",
                table, column
            ),
            SchemaError::ColumnType(ref table, ref column) => write!(
                formatter,
                "The column ‘{}’ of table ‘{}’ has unknown type. Possible new storage type in Sqlite3.",
                column, table,
            ),
        }
    }
}

impl Error for SchemaError {}

impl From<Sqlite3Error> for SchemaError {
    fn from(error: Sqlite3Error) -> SchemaError {
        SchemaError::Sqlite3(RefCount::new(error))
    }
}
