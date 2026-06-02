// This file is part of `i18n_provider_sqlite3-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_provider_sqlite3-rizzen-yazston` crate.

#![allow(unexpected_cfgs)]

use crate::{ProviderSqlite3Error, schema::*};
use i18n_core::LanguageTagRegistry;
use i18n_provider::{
    CollectionDetails, IdentifierDetails, LanguageData, LocalisationProviderTrait, ProviderError,
    RepositoryDetails,
};
use rusqlite::{CachedStatement, Connection, OpenFlags};

#[cfg(feature = "log")]
use log::{debug, error, trace};

use std::cmp::Ordering;
use std::collections::HashMap;

#[cfg(not(feature = "sync"))]
use std::rc::Rc as RefCount;

#[cfg(not(feature = "sync"))]
use std::cell::{OnceCell as OnceMut, RefCell as MutCell};

#[cfg(feature = "sync")]
#[cfg(target_has_atomic = "ptr")]
use std::sync::{Arc as RefCount, Mutex as MutCell, OnceLock as OnceMut};

use std::path::PathBuf;

/// `LocalisationProviderSqlite3` struct is an implementation of the
/// [`LocalisationProviderTrait`] trait, and uses SQLite3 as the data store for
/// the localisation data repository. The `LocalisationProviderSqlite3` instance
/// stores the directory path internally; there may be multiple
/// `LocalisationProviderSqlite3` instances, each having a different directory
/// path. An application can have multiple data stores for both application
/// localisation strings and data-package localisation strings.
///
/// As this provider is directory-based, there may be one or more SQLite3 files
/// present for the application's localisation. There may be a single file
/// `__all_in_one__.sqlite3` containing all the localisation strings of all the
/// collections (application and libraries, or data files), or there may be
/// `__all_in_one__.sqlite3` with multiple separate SQLite3 file for each
/// collection.
///
/// If `__all_in_one__.sqlite3` and separate collection files are present, then
/// the `__all_in_one__.sqlite3` is accessed first. If a string is missing in
/// the `__all_in_one__.sqlite3` then the separate collection file is accessed.
///
/// Will skip any non-SQLite3 files and subdirectories in the directory.
///
/// # Examples
///
/// ```
/// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
/// use i18n_provider::LocalisationProviderTrait;
/// use i18n_core::LanguageTagRegistry;
/// use std::rc::Rc;
/// use std::error::Error;
/// fn main() -> Result<(), Box<dyn Error>> {
///     let path = "./l10n/";
///     let registry = Rc::new( LanguageTagRegistry::default() );
///     let tag = registry.normalise( "en" )?;
///     let provider = LocalisationProviderSqlite3::try_new(
///         path,
///         &registry,
///         false,
///         false,
///     )?;
///     let strings = provider.messages(
///         "i18n_provider_sqlite3",
///         "path_conversion",
///         &tag,
///     )?;
///     assert_eq!( strings.len(), 1, "There should be 1 string." );
///     assert_eq!( strings[ 0 ].0.as_str(), "Conversion to {`PathBuf`} error.", "Not correct string." );
///     assert_eq!( strings[ 0 ].1.as_str(), "en-ZA", "Must be en-ZA." );
///     Ok( () )
/// }
/// ```
///
/// [`LocalisationProviderTrait`]: i18n_provider::LocalisationProviderTrait
pub struct LocalisationProviderSqlite3 {
    language_tag_registry: RefCount<LanguageTagRegistry>,
    language: RefCount<String>,
    queries: MutCell<HashMap<String, String>>,
    // 1st: in all_in_one, 2nd: as own sqlite3 file.
    collections: HashMap<String, (bool, bool)>,
    // Found language tags in the repository.
    languages: Vec<RefCount<String>>,

    #[cfg(not(feature = "sync"))]
    // ( ..., String) is schema_version
    connections: HashMap<String, (RefCount<Connection>, String)>,

    #[cfg(feature = "sync")]
    // Due to the Connection containing a RefCell field, instead the path to
    // the verified database file is stored.
    // ( ..., String) is schema_version
    connections: HashMap<String, (PathBuf, String)>,

    // Database cached data (long running sql queries)
    repository_details: OnceMut<RepositoryDetails>,
    collection_details: OnceMut<HashMap<String, CollectionDetails>>,
    use_database_cache: bool,

    // Indicate if language tags from database tables needs to be canonicalised.
    canonicalise: bool,
}

impl LocalisationProviderSqlite3 {
    /// Create a `LocalisationProviderSqlite3` type for the specified directory
    /// path.
    ///
    /// Will skip any non-SQLite3 files and subdirectories in the directory.
    ///
    /// The parameter `directory_path` is a path to the directory containing the
    /// localisation SQLite3 files, usually named `l10n`.
    ///
    /// The parameter `language_tag_registry` is the shared language tag registry.
    ///
    /// The parameter `use_database_cache` indicates that the provider should use
    /// the detailed data stored in the SQLite3 files.
    ///
    /// The parameter `canonicalise` with a value of `true` will result in language
    /// tags from the tables use `canonicalise()` instead of `normalise()` of the
    /// [`LanguageTagRegistry`] instance.
    ///
    /// Returns `ProviderSqlite3Error` when verifying that the path is a directory
    /// and does not contain `.sqlite3` files, or when a SQLite3 error occurs.
    pub fn try_new<T: TryInto<PathBuf>>(
        directory_path: T,
        language_tag_registry: &RefCount<LanguageTagRegistry>,
        use_database_cache: bool,
        canonicalise: bool,
    ) -> Result<Self, ProviderSqlite3Error> {
        let Ok(directory) = directory_path.try_into() else {
            return Err(ProviderSqlite3Error::PathConversion); // If not Infallible error.
        };
        if !directory.is_dir() {
            #[cfg(feature = "log")]
            error!("{} is not a directory.", directory.display());

            return Err(ProviderSqlite3Error::NotDirectory(directory));
        }

        // Build the connection and collection lists.
        #[cfg(not(feature = "sync"))]
        let mut connections = HashMap::<String, (RefCount<Connection>, String)>::new();

        #[cfg(feature = "sync")]
        let mut connections = HashMap::<String, (PathBuf, String)>::new();

        let mut canonicalised = HashMap::<RefCount<String>, String>::new();
        let mut collections = HashMap::<String, (bool, bool)>::new();
        let mut languages = Vec::<RefCount<String>>::new();
        let mut language_aio = None;
        let mut language_collection = None;
        let iterator = directory.read_dir()?; // If IO error is returned, usually it is a permission issue.
        for entry in iterator {
            let entry_data = entry?; // If IO error is returned, usually it is a permission issue.
            if let Some(extension) = entry_data.path().extension()
                && extension == "sqlite3"
            {
                let path = entry_data.path();
                let file_name = path.file_stem().unwrap().to_str().unwrap().to_string();

                #[cfg(log)]
                trace!("Sqlite3 file: {}", collection);

                if file_name.as_str().cmp("__all_in_one__") == Ordering::Equal {
                    match Connection::open_with_flags(
                        path.clone(),
                        OpenFlags::SQLITE_OPEN_READ_ONLY
                            | OpenFlags::SQLITE_OPEN_NO_MUTEX
                            | OpenFlags::SQLITE_OPEN_URI,
                    ) {
                        Err(_error) => {
                            #[cfg(feature = "log")]
                            error!("Unable to connect to {}: {}.", path.display(), _error);
                        }
                        Ok(connection) => {
                            let schema_version = verify_schema(&connection)?;
                            {
                                // Get language tags from connection
                                let mut statement = connection.prepare_cached(
                                    &query_select_language_tag(schema_version.as_str())?,
                                )?;
                                let mut rows = statement.query([])?;
                                while let Some(row) = rows.next()? {
                                    let string: String = row.get(0)?;
                                    let tag = if canonicalise {
                                        let tag =
                                            language_tag_registry.canonicalise(string.as_str())?;
                                        if string.as_str() != tag.as_str()
                                            && !canonicalised.contains_key(&tag)
                                        {
                                            canonicalised
                                                .insert(RefCount::clone(&tag), string.clone());
                                        }
                                        tag
                                    } else {
                                        language_tag_registry.normalise(string.as_str())?
                                    };
                                    if !languages.contains(&tag) {
                                        languages.push(tag);
                                    }
                                }
                            }
                            {
                                #[cfg(log)]
                                trace!("Obtaining language for: {}", path.display());

                                let mut statement =
                                    connection.prepare_cached(&query_repository_language())?;
                                let mut rows = statement.query([])?;
                                let mut string = String::new();
                                while let Some(row) = rows.next()? {
                                    string = row.get(0)?;
                                }
                                language_aio = Some(if canonicalise {
                                    let tag =
                                        language_tag_registry.canonicalise(string.as_str())?;
                                    if string.as_str() != tag.as_str()
                                        && !canonicalised.contains_key(&tag)
                                    {
                                        canonicalised.insert(RefCount::clone(&tag), string.clone());
                                    }
                                    tag
                                } else {
                                    language_tag_registry.normalise(string.as_str())?
                                });
                            }
                            {
                                let mut statement = connection
                                    .prepare_cached("SELECT identifier FROM collection")?;
                                let mut rows = statement.query([])?;
                                while let Some(row) = rows.next()? {
                                    let collection: String = row.get(0)?;

                                    #[cfg(log)]
                                    trace!("__all_in_one__.sqlite3 has collection: {}", collection);

                                    if let std::collections::hash_map::Entry::Vacant(e) =
                                        collections.entry(collection.clone())
                                    {
                                        e.insert((true, false));
                                    } else {
                                        let value = collections.get_mut(&collection).unwrap();
                                        value.0 = true;
                                    }
                                }
                            }

                            #[cfg(not(feature = "sync"))]
                            connections.insert(
                                "__all_in_one__".to_string(),
                                (RefCount::new(connection), schema_version),
                            );

                            #[cfg(feature = "sync")]
                            connections
                                .insert("__all_in_one__".to_string(), (path, schema_version));
                        }
                    }
                } else {
                    match Connection::open_with_flags(
                        path.clone(),
                        OpenFlags::SQLITE_OPEN_READ_ONLY
                            | OpenFlags::SQLITE_OPEN_NO_MUTEX
                            | OpenFlags::SQLITE_OPEN_URI,
                    ) {
                        Err(_error) => {
                            #[cfg(feature = "log")]
                            error!("Unable to connect to {}: {}.", path.display(), _error);
                        }
                        Ok(connection) => {
                            let schema_version = verify_schema(&connection)?;
                            {
                                // Get language tags from connection
                                let mut statement = connection.prepare_cached(
                                    &query_select_language_tag(schema_version.as_str())?,
                                )?;
                                let mut rows = statement.query([])?;
                                while let Some(row) = rows.next()? {
                                    let string: String = row.get(0)?;
                                    let tag = if canonicalise {
                                        let tag =
                                            language_tag_registry.canonicalise(string.as_str())?;
                                        if string.as_str() != tag.as_str()
                                            && !canonicalised.contains_key(&tag)
                                        {
                                            canonicalised
                                                .insert(RefCount::clone(&tag), string.clone());
                                        }
                                        tag
                                    } else {
                                        language_tag_registry.normalise(string.as_str())?
                                    };
                                    if !languages.contains(&tag) {
                                        languages.push(tag);
                                    }
                                }
                            }
                            {
                                if language_collection.is_none() {
                                    #[cfg(log)]
                                    trace!("Obtaining language for: {}", path.display());

                                    let mut statement =
                                        connection.prepare_cached(&query_repository_language())?;
                                    let mut rows = statement.query([])?;
                                    let mut string = String::new();
                                    while let Some(row) = rows.next()? {
                                        string = row.get(0)?;
                                    }
                                    language_collection = Some(if canonicalise {
                                        let tag =
                                            language_tag_registry.canonicalise(string.as_str())?;
                                        if string.as_str() != tag.as_str()
                                            && !canonicalised.contains_key(&tag)
                                        {
                                            canonicalised
                                                .insert(RefCount::clone(&tag), string.clone());
                                        }
                                        tag
                                    } else {
                                        language_tag_registry.normalise(string.as_str())?
                                    });
                                }
                            }

                            #[cfg(log)]
                            trace!("Added collection: {}", collection);

                            if collections.contains_key(&file_name) {
                                let value = collections.get_mut(&file_name).unwrap();
                                value.1 = true;
                            } else {
                                collections.insert(file_name.clone(), (false, true));
                            }

                            #[cfg(not(feature = "sync"))]
                            connections
                                .insert(file_name, (RefCount::new(connection), schema_version));

                            #[cfg(feature = "sync")]
                            connections.insert(file_name, (path, schema_version));
                        }
                    }
                }
            }
        }
        if collections.is_empty() {
            #[cfg(feature = "log")]
            error!("No sqlite3 files are found in {}.", directory.display());

            return Err(ProviderSqlite3Error::NoSqlite3Files(directory));
        }

        // Obtain the repository primary language.
        let language = if let Some(tag) = language_aio {
            if !languages.contains(&tag) {
                return Err(ProviderSqlite3Error::LanguageTag(tag.as_str().to_string()));
            }
            tag
        } else {
            if connections.len() != 1 {
                return Err(ProviderSqlite3Error::MissingAIO(directory));
            }
            if let Some(tag) = language_collection {
                if !languages.contains(&tag) {
                    return Err(ProviderSqlite3Error::LanguageTag(tag.as_str().to_string()));
                }
                tag
            } else {
                return Err(ProviderSqlite3Error::MissingLanguageKey(directory));
            }
        };

        Ok(LocalisationProviderSqlite3 {
            language_tag_registry: RefCount::clone(language_tag_registry),
            language,
            queries: MutCell::new(HashMap::<String, String>::new()),
            collections,
            languages,
            connections,
            repository_details: OnceMut::new(),
            collection_details: OnceMut::new(),
            use_database_cache,
            canonicalise,
        })
    }

    // Internal functions.

    #[cfg(not(feature = "sync"))]
    fn connection(
        &self,
        collection: &str,
        all_in_one: bool,
    ) -> Result<(RefCount<Connection>, &str), ProviderError> {
        #[cfg(feature = "log")]
        debug!(
            "Getting database connection for collection '{}'.",
            collection,
        );

        #[allow(unused_variables)]
        let Some(value) = self.collections.get(collection) else {
            return Err(ProviderError::CollectionNotFound(collection.to_string()));
        };
        if all_in_one && value.0 {
            let result = self.connections.get("__all_in_one__").unwrap();
            return Ok((RefCount::clone(&result.0), result.1.as_str()));
        }
        if value.1 {
            let result = self.connections.get(collection).unwrap();
            return Ok((RefCount::clone(&result.0), result.1.as_str()));
        }
        Err(ProviderError::CollectionNotFound(collection.to_string()))
    }

    #[cfg(feature = "sync")]
    fn connection_sync(
        &self,
        collection: &str,
        all_in_one: bool,
    ) -> Result<(Connection, &str), ProviderError> {
        #[cfg(feature = "log")]
        debug!(
            "Getting database connection for collection '{}'.",
            collection,
        );

        #[allow(unused_variables)]
        let Some(value) = self.collections.get(collection) else {
            return Err(ProviderError::CollectionNotFound(collection.to_string()));
        };
        if all_in_one && value.0 {
            let result = self.connections.get("__all_in_one__").unwrap();
            match Connection::open_with_flags(
                &result.0,
                OpenFlags::SQLITE_OPEN_READ_ONLY
                    | OpenFlags::SQLITE_OPEN_NO_MUTEX
                    | OpenFlags::SQLITE_OPEN_URI,
            ) {
                Ok(value) => return Ok((value, result.1.as_str())),

                // Possible Sqlite is concurrency lock on file.
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            }
        }
        if value.1 {
            let result = self.connections.get(collection).unwrap();
            match Connection::open_with_flags(
                &result.0,
                OpenFlags::SQLITE_OPEN_READ_ONLY
                    | OpenFlags::SQLITE_OPEN_NO_MUTEX
                    | OpenFlags::SQLITE_OPEN_URI,
            ) {
                Ok(value) => return Ok((value, result.1.as_str())),

                // Possible Sqlite is concurrency lock on file.
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            }
        }
        Err(ProviderError::CollectionNotFound(collection.to_string()))
    }

    // Fallback to <collection>.sqlite3 is handled by caller.
    fn find_strings(
        &self,
        collection: &str,
        identifier: &str,
        language_tag: &RefCount<String>,
        all_in_one: bool,
        only_one: bool,
        exact: bool,
    ) -> Result<Vec<(String, RefCount<String>)>, ProviderError> {
        #[cfg(feature = "log")]
        debug!(
            "Finding strings for identifier '{}' of collection '{}' for language tag '{}' with all_in_one: {}, \
            only_one: {}, and exact: {}.",
            identifier,
            collection,
            language_tag.as_str(),
            all_in_one,
            only_one,
            exact
        );

        // Get connection and schema_version.
        #[cfg(not(feature = "sync"))]
        let (connection, schema_version) = self.connection(collection, all_in_one)?;

        #[cfg(feature = "sync")]
        let (connection, schema_version) = self.connection_sync(collection, all_in_one)?;

        // Construct query identifier and get query statement.
        let mut query_identifier = "Pattern".to_string();
        if exact {
            query_identifier.push_str("Exact");
        }
        if all_in_one {
            query_identifier.push_str("Aio");
        }
        if only_one {
            query_identifier.push_str("One");
        }
        let mut _query: Option<String> = None;
        {
            #[cfg(not(feature = "sync"))]
            let borrow = self.queries.borrow();

            #[cfg(feature = "sync")]
            let borrow = self.queries.lock().unwrap();

            _query = borrow.get(&query_identifier).cloned();
        }
        if _query.is_none() {
            let query = match query_select_message(schema_version, only_one, exact) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Schema(error),
                    ))));
                }
            };

            #[cfg(not(feature = "sync"))]
            {
                {
                    self.queries
                        .borrow_mut()
                        .insert(query_identifier.clone(), query);
                }
                let borrow = self.queries.borrow();
                _query = borrow.get(&query_identifier).cloned();
            }

            #[cfg(feature = "sync")]
            {
                {
                    self.queries
                        .lock()
                        .unwrap()
                        .insert(query_identifier.clone(), query);
                }
                let borrow = self.queries.lock().unwrap();
                _query = borrow.get(&query_identifier).cloned();
            }
        }

        #[cfg(feature = "log")]
        debug!("SQL query string: [{}].", _query.as_ref().unwrap());

        let mut statement = match connection.prepare_cached(_query.unwrap().as_str()) {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        };
        let mut strings = Vec::<(String, RefCount<String>)>::new();
        if self.canonicalise {
            for tag in self.language_tag_registry.reverse_canoncalise(language_tag) {
                strings = get_strings(
                    &self.language_tag_registry,
                    self.canonicalise,
                    collection,
                    identifier,
                    strings,
                    &mut statement,
                    exact,
                    tag.to_string(),
                )?;
            }
        } else {
            for tag in self.language_tag_registry.reverse_normalise(language_tag) {
                strings = get_strings(
                    &self.language_tag_registry,
                    self.canonicalise,
                    collection,
                    identifier,
                    strings,
                    &mut statement,
                    exact,
                    tag.to_string(),
                )?;
            }
        };
        Ok(strings)
    }

    // Fallback to <collection>.sqlite3 is handled by caller.
    fn languages(
        &self,
        collection: &str,
        all_in_one: bool,
    ) -> Result<Vec<RefCount<String>>, ProviderError> {
        #[cfg(feature = "log")]
        debug!("Get languages for collection '{}'.", collection);

        // Get connection and schema_version.
        #[cfg(not(feature = "sync"))]
        let (connection, schema_version) = self.connection(collection, all_in_one)?;

        #[cfg(feature = "sync")]
        let (connection, schema_version) = self.connection_sync(collection, all_in_one)?;

        // Construct query identifier and get query statement.
        let mut query_identifier = "Languages".to_string();
        if all_in_one {
            query_identifier.push_str("Aio");
        }
        let mut _query: Option<String> = None;
        {
            #[cfg(not(feature = "sync"))]
            let borrow = self.queries.borrow();

            #[cfg(feature = "sync")]
            let borrow = self.queries.lock().unwrap();

            _query = borrow.get(&query_identifier).cloned();
        }
        if _query.is_none() {
            let query = match query_select_languages(schema_version) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Schema(error),
                    ))));
                }
            };

            #[cfg(not(feature = "sync"))]
            {
                {
                    self.queries
                        .borrow_mut()
                        .insert(query_identifier.clone(), query);
                }
                let borrow = self.queries.borrow();
                _query = borrow.get(&query_identifier).cloned();
            }

            #[cfg(feature = "sync")]
            {
                {
                    self.queries
                        .lock()
                        .unwrap()
                        .insert(query_identifier.clone(), query);
                }
                let borrow = self.queries.lock().unwrap();
                _query = borrow.get(&query_identifier).cloned();
            }
        }

        let mut statement = match connection.prepare_cached(_query.unwrap().as_str()) {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        };
        let mut languages = Vec::<RefCount<String>>::new();
        let mut rows = match statement.query([collection]) {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        };
        while let Some(row) = match rows.next() {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        } {
            let tag_raw: String = match row.get(0) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            };
            let language = if self.canonicalise {
                self.language_tag_registry
                    .as_ref()
                    .canonicalise(tag_raw.as_str())?
            } else {
                self.language_tag_registry
                    .as_ref()
                    .normalise(tag_raw.as_str())?
            };
            if !languages.contains(&language) {
                languages.push(language);
            }
        }
        Ok(languages)
    }

    // Fallback to <collection>.sqlite3 is handled by caller.
    fn identifier_languages(
        &self,
        collection: &str,
        identifier: &str,
        all_in_one: bool,
    ) -> Result<Vec<RefCount<String>>, ProviderError> {
        #[cfg(feature = "log")]
        debug!(
            "Get languages for identifier '{}' of collection '{}'.",
            identifier, collection,
        );

        // Get connection and schema_version.
        #[cfg(not(feature = "sync"))]
        let (connection, schema_version) = self.connection(collection, all_in_one)?;

        #[cfg(feature = "sync")]
        let (connection, schema_version) = self.connection_sync(collection, all_in_one)?;

        // Construct query identifier and get query statement.
        let mut query_identifier = "Identifier".to_string();
        if all_in_one {
            query_identifier.push_str("Aio");
        }
        let mut _query: Option<String> = None;
        {
            #[cfg(not(feature = "sync"))]
            let borrow = self.queries.borrow();

            #[cfg(feature = "sync")]
            let borrow = self.queries.lock().unwrap();

            _query = borrow.get(&query_identifier).cloned();
        }
        if _query.is_none() {
            let query = match query_select_identifier_languages(schema_version) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Schema(error),
                    ))));
                }
            };

            #[cfg(not(feature = "sync"))]
            {
                {
                    self.queries
                        .borrow_mut()
                        .insert(query_identifier.clone(), query);
                }
                let borrow = self.queries.borrow();
                _query = borrow.get(&query_identifier).cloned();
            }

            #[cfg(feature = "sync")]
            {
                {
                    self.queries
                        .lock()
                        .unwrap()
                        .insert(query_identifier.clone(), query);
                }
                let borrow = self.queries.lock().unwrap();
                _query = borrow.get(&query_identifier).cloned();
            }
        }

        let mut statement = match connection.prepare_cached(_query.unwrap().as_str()) {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        };
        let mut languages = Vec::<RefCount<String>>::new();
        let mut rows = match statement.query([identifier, collection]) {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        };
        while let Some(row) = match rows.next() {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        } {
            let tag_raw: String = match row.get(0) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            };

            let language = if self.canonicalise {
                self.language_tag_registry
                    .as_ref()
                    .canonicalise(tag_raw.as_str())?
            } else {
                self.language_tag_registry
                    .as_ref()
                    .normalise(tag_raw.as_str())?
            };
            if !languages.contains(&language) {
                languages.push(language);
            }
        }
        Ok(languages)
    }

    // Fallback to <collection>.sqlite3 is handled by caller.
    fn contributors(
        &self,
        collection: &str,
        language_tag: &RefCount<String>,
        all_in_one: bool,
    ) -> Result<Vec<String>, ProviderError> {
        #[cfg(feature = "log")]
        debug!(
            "Get contributors for collection '{}' for language tag '{}'.",
            collection,
            language_tag.as_str(),
        );

        // Get connection and schema_version.
        #[cfg(not(feature = "sync"))]
        let (connection, schema_version) = self.connection(collection, all_in_one)?;

        #[cfg(feature = "sync")]
        let (connection, schema_version) = self.connection_sync(collection, all_in_one)?;

        // Construct query identifier and get query statement.
        let mut query_identifier = "Contributors".to_string();
        if all_in_one {
            query_identifier.push_str("Aio");
        }
        let mut _query: Option<String> = None;
        {
            #[cfg(not(feature = "sync"))]
            let borrow = self.queries.borrow();

            #[cfg(feature = "sync")]
            let borrow = self.queries.lock().unwrap();

            _query = borrow.get(&query_identifier).cloned();
        }
        if _query.is_none() {
            let query = match query_select_contributors(schema_version) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Schema(error),
                    ))));
                }
            };

            #[cfg(not(feature = "sync"))]
            {
                {
                    self.queries
                        .borrow_mut()
                        .insert(query_identifier.clone(), query);
                }
                let borrow = self.queries.borrow();
                _query = borrow.get(&query_identifier).cloned();
            }

            #[cfg(feature = "sync")]
            {
                {
                    self.queries
                        .lock()
                        .unwrap()
                        .insert(query_identifier.clone(), query);
                }
                let borrow = self.queries.lock().unwrap();
                _query = borrow.get(&query_identifier).cloned();
            }
        }

        let mut statement = match connection.prepare_cached(_query.unwrap().as_str()) {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        };
        let mut contributors = Vec::<String>::new();
        if self.canonicalise {
            for tag in self.language_tag_registry.reverse_canoncalise(language_tag) {
                let mut rows = match statement.query([tag.as_str(), collection]) {
                    Ok(value) => value,
                    Err(error) => {
                        return Err(ProviderError::Custom(RefCount::new(Box::new(
                            ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                        ))));
                    }
                };
                while let Some(row) = match rows.next() {
                    Ok(value) => value,
                    Err(error) => {
                        return Err(ProviderError::Custom(RefCount::new(Box::new(
                            ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                        ))));
                    }
                } {
                    let contributor: String = match row.get(0) {
                        Ok(value) => value,
                        Err(error) => {
                            return Err(ProviderError::Custom(RefCount::new(Box::new(
                                ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                            ))));
                        }
                    };
                    if !contributors.contains(&contributor) {
                        contributors.push(contributor);
                    }
                }
            }
        } else {
            for tag in self.language_tag_registry.reverse_normalise(language_tag) {
                let mut rows = match statement.query([tag.as_str(), collection]) {
                    Ok(value) => value,
                    Err(error) => {
                        return Err(ProviderError::Custom(RefCount::new(Box::new(
                            ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                        ))));
                    }
                };
                while let Some(row) = match rows.next() {
                    Ok(value) => value,
                    Err(error) => {
                        return Err(ProviderError::Custom(RefCount::new(Box::new(
                            ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                        ))));
                    }
                } {
                    let contributor: String = match row.get(0) {
                        Ok(value) => value,
                        Err(error) => {
                            return Err(ProviderError::Custom(RefCount::new(Box::new(
                                ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                            ))));
                        }
                    };
                    if !contributors.contains(&contributor) {
                        contributors.push(contributor);
                    }
                }
            }
        };
        Ok(contributors)
    }

    // Fallback to <collection>.sqlite3 is handled by caller.
    fn count(
        &self,
        collection: &str,
        language_tag: &RefCount<String>,
        all_in_one: bool,
    ) -> Result<usize, ProviderError> {
        #[cfg(feature = "log")]
        debug!(
            "Get string count for collection '{}' for language tag '{}'.",
            collection,
            language_tag.as_str(),
        );

        // Get connection and schema_version.
        #[cfg(not(feature = "sync"))]
        let (connection, schema_version) = self.connection(collection, all_in_one)?;

        #[cfg(feature = "sync")]
        let (connection, schema_version) = self.connection_sync(collection, all_in_one)?;

        // Construct query identifier and get query statement.
        let mut query_identifier = "Count".to_string();
        if all_in_one {
            query_identifier.push_str("Aio");
        }
        let mut _query: Option<String> = None;
        {
            #[cfg(not(feature = "sync"))]
            let borrow = self.queries.borrow();

            #[cfg(feature = "sync")]
            let borrow = self.queries.lock().unwrap();

            _query = borrow.get(&query_identifier).cloned();
        }

        if _query.is_none() {
            let query = match query_select_count(schema_version) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Schema(error),
                    ))));
                }
            };

            #[cfg(not(feature = "sync"))]
            {
                {
                    self.queries
                        .borrow_mut()
                        .insert(query_identifier.clone(), query);
                }
                let borrow = self.queries.borrow();
                _query = borrow.get(&query_identifier).cloned();
            }

            #[cfg(feature = "sync")]
            {
                {
                    self.queries
                        .lock()
                        .unwrap()
                        .insert(query_identifier.clone(), query);
                }
                let borrow = self.queries.lock().unwrap();
                _query = borrow.get(&query_identifier).cloned();
            }
        }

        let mut statement = match connection.prepare_cached(_query.unwrap().as_str()) {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        };
        let mut total_count = 0isize; // rusqlite no longer supports usize, u64, and u128
        if self.canonicalise {
            for tag in self.language_tag_registry.reverse_canoncalise(language_tag) {
                let mut rows = match statement.query([tag.as_str(), collection]) {
                    Ok(value) => value,
                    Err(error) => {
                        return Err(ProviderError::Custom(RefCount::new(Box::new(
                            ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                        ))));
                    }
                };
                while let Some(row) = match rows.next() {
                    Ok(value) => value,
                    Err(error) => {
                        return Err(ProviderError::Custom(RefCount::new(Box::new(
                            ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                        ))));
                    }
                } {
                    let count: isize = match row.get(0) {
                        Ok(value) => value,
                        Err(error) => {
                            return Err(ProviderError::Custom(RefCount::new(Box::new(
                                ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                            ))));
                        }
                    };
                    total_count += count;
                }
            }
        } else {
            for tag in self.language_tag_registry.reverse_normalise(language_tag) {
                let mut rows = match statement.query([tag.as_str(), collection]) {
                    Ok(value) => value,
                    Err(error) => {
                        return Err(ProviderError::Custom(RefCount::new(Box::new(
                            ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                        ))));
                    }
                };
                while let Some(row) = match rows.next() {
                    Ok(value) => value,
                    Err(error) => {
                        return Err(ProviderError::Custom(RefCount::new(Box::new(
                            ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                        ))));
                    }
                } {
                    let count: isize = match row.get(0) {
                        Ok(value) => value,
                        Err(error) => {
                            return Err(ProviderError::Custom(RefCount::new(Box::new(
                                ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                            ))));
                        }
                    };
                    total_count += count;
                }
            }
        };
        Ok(total_count.try_into().unwrap())
    }

    // Fallback to <collection>.sqlite3 is handled by caller.
    fn default_language(
        &self,
        collection: &str,
        all_in_one: bool,
    ) -> Result<Option<RefCount<String>>, ProviderError> {
        #[cfg(feature = "log")]
        debug!("Get default language for collection '{}'", collection,);

        // Get connection and schema_version.
        #[cfg(not(feature = "sync"))]
        let (connection, schema_version) = self.connection(collection, all_in_one)?;

        #[cfg(feature = "sync")]
        let (connection, schema_version) = self.connection_sync(collection, all_in_one)?;

        // Construct query identifier and get query statement.
        let mut query_identifier = "Default".to_string();
        if all_in_one {
            query_identifier.push_str("Aio");
        }
        let mut _query: Option<String> = None;
        {
            #[cfg(not(feature = "sync"))]
            let borrow = self.queries.borrow();

            #[cfg(feature = "sync")]
            let borrow = self.queries.lock().unwrap();

            _query = borrow.get(&query_identifier).cloned();
        }
        if _query.is_none() {
            let query = match query_select_collection_language(schema_version) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Schema(error),
                    ))));
                }
            };

            #[cfg(not(feature = "sync"))]
            {
                {
                    self.queries
                        .borrow_mut()
                        .insert(query_identifier.clone(), query);
                }
                let borrow = self.queries.borrow();
                _query = borrow.get(&query_identifier).cloned();
            }

            #[cfg(feature = "sync")]
            {
                {
                    self.queries
                        .lock()
                        .unwrap()
                        .insert(query_identifier.clone(), query);
                }
                let borrow = self.queries.lock().unwrap();
                _query = borrow.get(&query_identifier).cloned();
            }
        }

        let mut statement = match connection.prepare_cached(_query.unwrap().as_str()) {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        };
        let mut language: Option<RefCount<String>> = None;
        let mut rows = match statement.query([collection]) {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        };
        while let Some(row) = match rows.next() {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        } {
            let tag_raw: String = match row.get(0) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            };
            language = if self.canonicalise {
                Some(
                    self.language_tag_registry
                        .as_ref()
                        .canonicalise(tag_raw.as_str())?,
                )
            } else {
                Some(
                    self.language_tag_registry
                        .as_ref()
                        .normalise(tag_raw.as_str())?,
                )
            };
        }
        Ok(language)
    }

    // If __all_in_one__.sqlite3 fails, fallback to <collection>.sqlite3
    fn build_cache(&self) -> Result<(), ProviderError> {
        #[cfg(feature = "log")]
        debug!("Building details cache.");

        let mut collections_details = HashMap::<String, CollectionDetails>::new();
        let mut languages_repo = HashMap::<RefCount<String>, LanguageData>::new();
        let mut total_strings_repo = 0usize;
        let mut collections_repo = Vec::<String>::new();
        let mut contributors_repo = Vec::<String>::new();

        // Get details info per collection
        let collections_iterator = self.collections.iter();
        for collection in collections_iterator {
            collections_repo.push(collection.0.to_string());
            let mut languages_col = HashMap::<RefCount<String>, LanguageData>::new();
            let mut total_strings_col = 0usize;
            let mut contributors_col = Vec::<String>::new();

            // Get languages
            let mut languages = Vec::<RefCount<String>>::new();
            if collection.1.0 {
                // In __all_in_one__.sqlite3
                languages = self.languages(collection.0, true)?;
                let languages_iterator = languages.iter();
                for language in languages_iterator {
                    languages_col.insert(
                        RefCount::clone(language),
                        LanguageData {
                            count: 0usize,
                            ratio: 0f32,
                            contributors: Vec::<String>::new(),
                        },
                    );
                    if !languages_repo.contains_key(language) {
                        languages_repo.insert(
                            RefCount::clone(language),
                            LanguageData {
                                count: 0usize,
                                ratio: 0f32,
                                contributors: Vec::<String>::new(),
                            },
                        );
                    }
                }
            }
            if collection.1.1 {
                // Has own <collection>.sqlite3
                let languages_separate = self.languages(collection.0, false)?;
                let languages_iterator = languages_separate.iter();
                for language in languages_iterator {
                    if !languages.contains(language) {
                        languages.push(RefCount::clone(language));
                        languages_col.insert(
                            RefCount::clone(language),
                            LanguageData {
                                count: 0usize,
                                ratio: 0f32,
                                contributors: Vec::<String>::new(),
                            },
                        );
                    }
                    if !languages_repo.contains_key(language) {
                        languages_repo.insert(
                            RefCount::clone(language),
                            LanguageData {
                                count: 0usize,
                                ratio: 0f32,
                                contributors: Vec::<String>::new(),
                            },
                        );
                    }
                }
            }

            #[cfg(feature = "log")]
            debug!("Got languages.");

            // Get default language
            let mut language = None;
            if collection.1.0 {
                language = self.default_language(collection.0, true)?;
            }
            if language.is_none() && collection.1.1 {
                language = self.default_language(collection.0, false)?;
            }
            if language.is_none() {
                return Err(ProviderError::DefaultLanguage(collection.0.to_string()));
            }
            if !languages_col.contains_key(language.as_ref().unwrap()) {
                return Err(ProviderError::InvalidDefaultLanguage(
                    collection.0.to_string(),
                ));
            }
            let language_col = RefCount::clone(language.as_ref().unwrap());

            #[cfg(feature = "log")]
            debug!("Got default language.");

            // Build language data
            let languages_iterator = languages.iter();
            for language in languages_iterator {
                let language_data = languages_col.get_mut(language).unwrap();
                if collection.1.0 {
                    language_data.contributors = self.contributors(collection.0, language, true)?;
                    let contributors_iterator = language_data.contributors.iter();
                    for contributor in contributors_iterator {
                        if !contributors_col.contains(contributor) {
                            contributors_col.push(contributor.to_string());
                        }
                        if !contributors_repo.contains(contributor) {
                            contributors_repo.push(contributor.to_string());
                        }
                    }
                }
                if collection.1.1 {
                    let contributors_separate = self.contributors(collection.0, language, false)?;
                    let contributors_iterator = contributors_separate.iter();
                    for contributor in contributors_iterator {
                        if !language_data.contributors.contains(contributor) {
                            language_data.contributors.push(contributor.to_string());
                        }
                        if !contributors_col.contains(contributor) {
                            contributors_col.push(contributor.to_string());
                        }
                        if !contributors_repo.contains(contributor) {
                            contributors_repo.push(contributor.to_string());
                        }
                    }
                }

                if collection.1.0 {
                    language_data.count = self.count(collection.0, language, true)?;
                }
                if collection.1.1 {
                    language_data.count += self.count(collection.0, language, false)?;
                }
                let repository_language = languages_repo.get_mut(language).unwrap();
                repository_language.count += language_data.count;
                total_strings_col += language_data.count;
                total_strings_repo += language_data.count;
            }
            let mut _count = 0usize;
            {
                let default_language_data = languages_col.get(&language_col).unwrap();
                _count = default_language_data.count;
            }
            let languages_iterator = languages_col.iter_mut();
            for language_data in languages_iterator {
                language_data.1.ratio = language_data.1.count as f32 / _count as f32;
            }

            #[cfg(feature = "log")]
            debug!("Got language data.");

            collections_details.insert(
                collection.0.to_string(),
                CollectionDetails {
                    languages: languages_col,
                    language: language_col,
                    total_strings: total_strings_col,
                    contributors: contributors_col,
                },
            );
        }

        #[cfg(feature = "log")]
        debug!("Collections done.");

        let mut _count = 0usize;
        {
            let default_language_data = languages_repo.get(&self.language).unwrap();
            _count = default_language_data.count;
        }
        let languages_iterator = languages_repo.iter_mut();
        for language_data in languages_iterator {
            language_data.1.ratio = language_data.1.count as f32 / _count as f32;
        }
        let _ = self.collection_details.set(collections_details);
        let _ = self.repository_details.set(RepositoryDetails {
            languages: languages_repo,
            language: RefCount::clone(&self.language),
            total_strings: total_strings_repo,
            collections: collections_repo,
            contributors: contributors_repo,
        });
        Ok(())
    }

    fn retrieve_cache(&self) -> Result<(), ProviderError> {
        #[cfg(feature = "log")]
        debug!("Retrieving details cache from database.");

        let mut collections_details = HashMap::<String, CollectionDetails>::new();
        let mut languages = HashMap::<RefCount<String>, LanguageData>::new();
        let mut language = RefCount::clone(&self.language);
        let mut total_strings = 0usize;
        let mut contributors = Vec::<String>::new();

        // Retrieve from database.
        let mut all_in_one = false;

        // Get connection and schema_version.
        #[cfg(not(feature = "sync"))]
        let (connection, schema_version) =
            if let Some(value) = self.connections.get("__all_in_one__") {
                all_in_one = true;
                value
            } else {
                let mut keys = self.connections.keys();
                let key = keys.next().unwrap();
                self.connections.get(key).unwrap()
            };

        #[cfg(feature = "sync")]
        let (connection, schema_version) =
            if let Some((path, version)) = self.connections.get("__all_in_one__") {
                // this is a path, create the Connection instance.
                match Connection::open_with_flags(
                    &path,
                    OpenFlags::SQLITE_OPEN_READ_ONLY
                        | OpenFlags::SQLITE_OPEN_NO_MUTEX
                        | OpenFlags::SQLITE_OPEN_URI,
                ) {
                    Ok(connection) => {
                        all_in_one = true;
                        (connection, version.as_str())
                    }

                    // Possible Sqlite is concurrency lock on file.
                    Err(error) => {
                        return Err(ProviderError::Custom(RefCount::new(Box::new(
                            ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                        ))));
                    }
                }
            } else {
                let mut keys = self.connections.keys();
                let key = keys.next().unwrap();
                if let Some((path, version)) = self.connections.get(key) {
                    match Connection::open_with_flags(
                        &path,
                        OpenFlags::SQLITE_OPEN_READ_ONLY
                            | OpenFlags::SQLITE_OPEN_NO_MUTEX
                            | OpenFlags::SQLITE_OPEN_URI,
                    ) {
                        Ok(connection) => (connection, version.as_str()),

                        // Possible Sqlite is concurrency lock on file.
                        Err(error) => {
                            return Err(ProviderError::Custom(RefCount::new(Box::new(
                                ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                            ))));
                        }
                    }
                } else {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::PathConversion,
                    ))));
                }
            };

        // First construct the collection data.

        // Construct query identifier and get query statement.
        let mut query_identifier = "CollectionData".to_string();
        if all_in_one {
            query_identifier.push_str("Aio");
        }
        let mut _query: Option<String> = None;
        {
            #[cfg(not(feature = "sync"))]
            let borrow = self.queries.borrow();

            #[cfg(feature = "sync")]
            let borrow = self.queries.lock().unwrap();

            _query = borrow.get(&query_identifier).cloned();
        }
        if _query.is_none() {
            let query = match query_select_collection_data(schema_version) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Schema(error),
                    ))));
                }
            };

            #[cfg(not(feature = "sync"))]
            {
                {
                    self.queries
                        .borrow_mut()
                        .insert(query_identifier.clone(), query);
                }
                let borrow = self.queries.borrow();
                _query = borrow.get(&query_identifier).cloned();
            }

            #[cfg(feature = "sync")]
            {
                {
                    self.queries
                        .lock()
                        .unwrap()
                        .insert(query_identifier.clone(), query);
                }
                let borrow = self.queries.lock().unwrap();
                _query = borrow.get(&query_identifier).cloned();
            }
        }
        let mut statement = match connection.prepare_cached(_query.unwrap().as_str()) {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        };
        let mut rows = match statement.query([]) {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        };
        while let Some(row) = match rows.next() {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        } {
            // rowID, collection, String, count, contributor
            let collection: String = match row.get(1) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            };
            let string: String = match row.get(2) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            };
            let tag = if self.canonicalise {
                self.language_tag_registry
                    .as_ref()
                    .canonicalise(string.as_str())?
            } else {
                self.language_tag_registry
                    .as_ref()
                    .normalise(string.as_str())?
            };
            let count: isize = match row.get(3) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            };
            let contributor: String = match row.get(4) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            };
            let tag_contributors = contributor.split("\t").map(|x| x.to_string()).collect();
            if !self.languages.contains(&tag) {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::LanguageTag(tag.as_str().to_string()),
                ))));
            }
            if !self.collections.contains_key(&collection) {
                if collection.as_str() == "_" {
                    // Repository totals data
                    language = tag;
                    total_strings = count.cast_unsigned();
                    contributors = tag_contributors;
                } else {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Collection(collection.clone()),
                    ))));
                }
            } else {
                // insert into collections
                collections_details.insert(
                    collection,
                    CollectionDetails {
                        languages: HashMap::<RefCount<String>, LanguageData>::new(),
                        language: tag,
                        total_strings: count.cast_unsigned(),
                        contributors: tag_contributors,
                    },
                );
            }
        }

        // Second part construct language data.

        // Construct query identifier and get query statement.
        let mut query_identifier = "LanguageData".to_string();
        if all_in_one {
            query_identifier.push_str("Aio");
        }
        let mut _query: Option<String> = None;
        {
            #[cfg(not(feature = "sync"))]
            let borrow = self.queries.borrow();

            #[cfg(feature = "sync")]
            let borrow = self.queries.lock().unwrap();

            _query = borrow.get(&query_identifier).cloned();
        }

        #[cfg(not(feature = "sync"))]
        if _query.is_none() {
            {
                let query = match query_select_language_data(schema_version) {
                    Ok(value) => value,
                    Err(error) => {
                        return Err(ProviderError::Custom(RefCount::new(Box::new(
                            ProviderSqlite3Error::Schema(error),
                        ))));
                    }
                };
                self.queries
                    .borrow_mut()
                    .insert(query_identifier.clone(), query);
            }
            let borrow = self.queries.borrow();
            _query = borrow.get(&query_identifier).cloned();
        }

        #[cfg(feature = "sync")]
        if _query.is_none() {
            {
                let query = match query_select_language_data(schema_version) {
                    Ok(value) => value,
                    Err(error) => {
                        return Err(ProviderError::Custom(RefCount::new(Box::new(
                            ProviderSqlite3Error::Schema(error),
                        ))));
                    }
                };
                self.queries
                    .lock()
                    .unwrap()
                    .insert(query_identifier.clone(), query);
            }
            let borrow = self.queries.lock().unwrap();
            _query = borrow.get(&query_identifier).cloned();
        }

        let mut statement = match connection.prepare_cached(_query.unwrap().as_str()) {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        };
        let mut rows = match statement.query([]) {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        };
        while let Some(row) = match rows.next() {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        } {
            // rowID, collection, String, count, ratio, contributor
            let collection: String = match row.get(1) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            };
            let string: String = match row.get(2) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            };
            let tag = if self.canonicalise {
                self.language_tag_registry
                    .as_ref()
                    .canonicalise(string.as_str())?
            } else {
                self.language_tag_registry
                    .as_ref()
                    .normalise(string.as_str())?
            };
            let count: isize = match row.get(3) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            };
            let ratio: f32 = match row.get(4) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            };
            let contributor: String = match row.get(5) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            };
            let tag_contributors = contributor.split("\t").map(|x| x.to_string()).collect();
            if !self.collections.contains_key(&collection) {
                if collection.as_str() == "_" {
                    if !self.languages.contains(&tag) {
                        return Err(ProviderError::Custom(RefCount::new(Box::new(
                            ProviderSqlite3Error::CollectionLanguageTag(
                                collection.clone(),
                                tag.as_str().to_string(),
                            ),
                        ))));
                    } else {
                        // repository languages
                        languages.insert(
                            tag,
                            LanguageData {
                                count: count.cast_unsigned(),
                                ratio,
                                contributors: tag_contributors,
                            },
                        );
                    }
                } else {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Collection(collection.clone()),
                    ))));
                }
            } else {
                if !self.languages.contains(&tag) {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::CollectionLanguageTag(
                            collection.clone(),
                            tag.as_str().to_string(),
                        ),
                    ))));
                } else {
                    // collection details
                    let Some(data) = collections_details.get_mut(&collection) else {
                        return Err(ProviderError::Custom(RefCount::new(Box::new(
                            ProviderSqlite3Error::MissingCollection(collection.clone()),
                        ))));
                    };
                    data.languages.insert(
                        tag,
                        LanguageData {
                            count: count.cast_unsigned(),
                            ratio,
                            contributors: tag_contributors,
                        },
                    );
                }
            }
        }
        let _ = self.collection_details.set(collections_details);

        // Finalise the repository data.

        #[cfg(not(feature = "sync"))]
        let collections: Vec<String> = self
            .collection_details
            .get()
            .unwrap()
            .keys()
            .map(|x| x.to_string())
            .collect();

        #[cfg(feature = "sync")]
        let collections: Vec<String> = self
            .collection_details
            .get()
            .unwrap()
            .keys()
            .map(|x| x.to_string())
            .collect();

        let _ = self.repository_details.set(RepositoryDetails {
            languages,
            language,
            total_strings,
            collections,
            contributors,
        });
        Ok(())
    }
}

impl LocalisationProviderTrait for LocalisationProviderSqlite3 {
    /// Obtain a localisation string as `(`[`String`]`, `[`Rc`]`<`[`String`]`>)`
    /// from the data repository for the provided parameters, though if an exact
    /// match is missing, then search using similar language tags, else [`None`]
    /// returned, indicating no possible match exists. [`Rc`] can be replaced with
    /// [`Arc`] when using the feature `sync`.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository. The `ProviderError` contains the actual error
    /// [`ProviderSqlite3Error`], which usually indicates there was a SQLite3 error.
    ///
    /// # Examples
    ///
    /// ```
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_provider::LocalisationProviderTrait;
    /// use i18n_core::LanguageTagRegistry;
    /// use std::rc::Rc;
    /// use std::error::Error;
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     let path = "./l10n/";
    ///     let registry = Rc::new(LanguageTagRegistry::default());
    ///     let tag = registry.normalise("en")?;
    ///     let provider = LocalisationProviderSqlite3::try_new(
    ///         path,
    ///         &registry,
    ///         false,
    ///         false,
    ///     )?;
    ///     let string = provider.message(
    ///         "i18n_provider_sqlite3",
    ///         "path_conversion",
    ///         &tag,
    ///     )?.unwrap();
    ///     assert_eq!(
    ///         string.0.as_str(),
    ///         "Conversion to {`PathBuf`} error.",
    ///         "Not correct string."
    ///     );
    ///     assert_eq!(string.1.as_str(), "en-ZA", "Must be en-ZA.");
    ///     Ok(())
    /// }
    /// ```
    ///
    /// [`Rc`]: std::rc::Rc
    /// [`Arc`]: std::sync::Arc
    fn message(
        &self,
        collection: &str,
        identifier: &str,
        language_tag: &RefCount<String>,
    ) -> Result<Option<(String, RefCount<String>)>, ProviderError> {
        #[cfg(feature = "log")]
        debug!(
            "Finding one string for identifier '{}' of collection '{}' for language tag '{}'.",
            identifier,
            collection,
            language_tag.as_str()
        );

        let Some(collection_files) = self.collections.get(collection) else {
            return Err(ProviderError::CollectionNotFound(collection.to_string()));
        };

        // Try __all_in_one__.sqlite3 first.
        if collection_files.0 {
            #[cfg(feature = "log")]
            debug!("Trying the '__all_in_one__.sqlite3' for string.");

            let mut strings =
                self.find_strings(collection, identifier, language_tag, true, true, false)?;
            if !strings.is_empty() {
                return Ok(strings.pop());
            }
        }

        // Not found in __all_in_one__.sqlite3 or not present. Trying individual
        // <collection>.sqlite3 file.
        #[cfg(feature = "log")]
        debug!("Trying the collection sqlite3 file for string.");

        if collection_files.1 {
            let mut strings =
                self.find_strings(collection, identifier, language_tag, false, true, false)?;
            if !strings.is_empty() {
                return Ok(strings.pop());
            }
        }
        Ok(None)
    }

    /// Obtain a localisation string as `(`[`String`]`, `[`Rc`]`<`[`String`]`>)`
    /// only if there is an exact match in the data repository for the provided
    /// parameters, else [`None`] is returned, indicating no exact match exists.
    /// [`Rc`] can be replaced with [`Arc`] when using the feature `sync`.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository. The `ProviderError` contains the actual error
    /// [`ProviderSqlite3Error`], which usually indicates there was a SQLite3 error.
    ///
    /// # Examples
    ///
    /// ```
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_provider::LocalisationProviderTrait;
    /// use i18n_core::LanguageTagRegistry;
    /// use std::rc::Rc;
    /// use std::error::Error;
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     let path = "./l10n/";
    ///     let registry = Rc::new(LanguageTagRegistry::default());
    ///     let tag = registry.normalise("en-ZA")?;
    ///     let provider = LocalisationProviderSqlite3::try_new(
    ///         path,
    ///         &registry,
    ///         false,
    ///         false,
    ///     )?;
    ///     let string = provider.message_exact_match(
    ///         "i18n_provider_sqlite3",
    ///         "path_conversion",
    ///         &tag,
    ///     )?.unwrap();
    ///     assert_eq!(
    ///         string.0.as_str(),
    ///         "Conversion to {`PathBuf`} error.",
    ///         "Not correct string."
    ///     );
    ///     assert_eq!(string.1.as_str(), "en-ZA", "Must be en-ZA.");
    ///     Ok(())
    /// }
    /// ```
    ///
    /// [`Rc`]: std::rc::Rc
    /// [`Arc`]: std::sync::Arc
    fn message_exact_match(
        &self,
        collection: &str,
        identifier: &str,
        language_tag: &RefCount<String>,
    ) -> Result<Option<(String, RefCount<String>)>, ProviderError> {
        #[cfg(feature = "log")]
        debug!(
            "Finding strings for identifier '{}' of collection '{}' for language tag '{}'.",
            identifier,
            collection,
            language_tag.as_str()
        );

        let Some(collection_files) = self.collections.get(collection) else {
            return Err(ProviderError::CollectionNotFound(collection.to_string()));
        };

        // Try __all_in_one__.sqlite3 first.
        if collection_files.0 {
            #[cfg(feature = "log")]
            debug!("Trying the '__all_in_one__.sqlite3' for exact match string.");

            let mut strings =
                self.find_strings(collection, identifier, language_tag, true, true, true)?;
            if !strings.is_empty() {
                return Ok(strings.pop());
            }
        }

        // Not found in __all_in_one__.sqlite3 or not present. Trying individual
        // <collection>.sqlite3 file.
        #[cfg(feature = "log")]
        debug!("Trying the collection sqlite3 file for exact match string.");

        if collection_files.1 {
            let mut strings =
                self.find_strings(collection, identifier, language_tag, false, true, true)?;
            if !strings.is_empty() {
                return Ok(strings.pop());
            }
        }
        Ok(None)
    }

    /// Similar to `message()`, except that the provider returns all the strings
    /// matching the requested tag.
    ///
    /// An empty [`Vec`] returned indicates the provider has no match.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository. The `ProviderError` contains the actual error
    /// [`ProviderSqlite3Error`], which usually indicates there was a SQLite3 error.
    ///
    /// # Examples
    ///
    /// ```
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_provider::LocalisationProviderTrait;
    /// use i18n_core::LanguageTagRegistry;
    /// use std::rc::Rc;
    /// use std::error::Error;
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     let path = "./l10n/";
    ///     let registry = Rc::new(LanguageTagRegistry::default());
    ///     let tag = registry.normalise("en")?;
    ///     let provider = LocalisationProviderSqlite3::try_new(
    ///         path,
    ///         &registry,
    ///         false,
    ///         false,
    ///     )?;
    ///     let strings = provider.messages(
    ///         "i18n_provider_sqlite3",
    ///         "path_conversion",
    ///         &tag,
    ///     )?;
    ///     assert_eq!(strings.len(), 1, "There should be 1 string.");
    ///     assert_eq!(
    ///         strings[ 0 ].0.as_str(),
    ///         "Conversion to {`PathBuf`} error.",
    ///         "Not correct string."
    ///     );
    ///     assert_eq!(strings[ 0 ].1.as_str(), "en-ZA", "Must be en-ZA.");
    ///     Ok(())
    /// }
    /// ```
    ///
    /// [`Rc`]: std::rc::Rc
    /// [`Arc`]: std::sync::Arc
    fn messages(
        &self,
        collection: &str,
        identifier: &str,
        language_tag: &RefCount<String>,
    ) -> Result<Vec<(String, RefCount<String>)>, ProviderError> {
        #[cfg(feature = "log")]
        debug!(
            "Finding strings for identifier '{}' of collection '{}' for language tag '{}'.",
            identifier,
            collection,
            language_tag.as_str()
        );

        let Some(collection_files) = self.collections.get(collection) else {
            return Err(ProviderError::CollectionNotFound(collection.to_string()));
        };
        let mut strings = Vec::<(String, RefCount<String>)>::new();

        // Try __all_in_one__.sqlite3 first.
        if collection_files.0 {
            #[cfg(feature = "log")]
            debug!("Trying the '__all_in_one__.sqlite3' for strings.");

            strings =
                self.find_strings(collection, identifier, language_tag, true, false, false)?;
            if !strings.is_empty() {
                return Ok(strings);
            }
        }

        // Not found in __all_in_one__.sqlite3 or not present. Trying individual
        // <collection>.sqlite3 file.
        #[cfg(feature = "log")]
        debug!("Trying the collection sqlite3 file for strings.");

        if collection_files.1 {
            strings =
                self.find_strings(collection, identifier, language_tag, false, false, false)?;
        }
        Ok(strings)
    }

    /// Obtain the information details [`IdentifierDetails`] of an identifier within
    /// a collection.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository. The `ProviderError` contains the actual error
    /// [`ProviderSqlite3Error`], which usually indicates there was a SQLite3 error.
    ///
    /// # Examples
    ///
    /// ```
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_provider::LocalisationProviderTrait;
    /// use i18n_core::LanguageTagRegistry;
    /// use std::rc::Rc;
    /// use std::error::Error;
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     let path = "./l10n/";
    ///     let registry = Rc::new( LanguageTagRegistry::default() );
    ///     let provider = LocalisationProviderSqlite3::try_new(
    ///         path,
    ///         &registry,
    ///         false,
    ///         false,
    ///     )?;
    ///     let details = provider.identifier_details(
    ///         "application",
    ///         "example",
    ///     )?;
    ///     assert_eq!( details.language, registry.normalise( "en-US" )?, "Should be en-US." );
    ///     assert_eq!( details.languages.iter().count(), 2, "Should be 2 languages" );
    ///     Ok( () )
    /// }
    /// ```
    fn identifier_details(
        &self,
        collection: &str,
        identifier: &str,
    ) -> Result<IdentifierDetails, ProviderError> {
        #[cfg(feature = "log")]
        debug!(
            "Getting identifier details for '{}' of collection '{}'.",
            identifier, collection
        );

        let collections = match self.collection_details.get() {
            None => {
                self.build_cache()?;
                self.collection_details.get().unwrap()
            }
            Some(value) => value,
        };
        match collections.get(collection) {
            None => Err(ProviderError::CollectionNotFound(collection.to_string())),
            Some(collection_details) => {
                let mut languages = self.identifier_languages(collection, identifier, true)?;
                if languages.is_empty() {
                    languages = self.identifier_languages(collection, identifier, false)?;
                }
                Ok(IdentifierDetails {
                    languages,
                    language: RefCount::clone(&collection_details.language),
                })
            }
        }
    }

    /// Obtain the information details [`CollectionDetails`] of a collection.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository. The `ProviderError` contains the actual error
    /// [`ProviderSqlite3Error`], which usually indicates there was a SQLite3 error.
    ///
    /// # Examples
    ///
    /// ```
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_provider::LocalisationProviderTrait;
    /// use i18n_core::LanguageTagRegistry;
    /// use std::rc::Rc;
    /// use std::error::Error;
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     let path = "./l10n/";
    ///     let registry = Rc::new(LanguageTagRegistry::default());
    ///     let provider = LocalisationProviderSqlite3::try_new(
    ///         path,
    ///         &registry,
    ///         false,
    ///         false,
    ///     )?;
    ///     let details = provider.collection_details(
    ///         "i18n_provider_sqlite3",
    ///     )?;
    ///     assert_eq!(details.language, registry.normalise("en-ZA")?, "Should be en-ZA.");
    ///     assert_eq!(details.languages.iter().count(), 2, "Should be 2 languages");
    ///     assert_eq!(details.total_strings, 40, "Should be 40 strings for collection");
    ///     Ok(())
    /// }
    /// ```
    fn collection_details(&self, collection: &str) -> Result<&CollectionDetails, ProviderError> {
        #[cfg(feature = "log")]
        debug!("Getting collection details for '{}'.", collection);

        let collections = match self.collection_details.get() {
            None => {
                self.build_cache()?;
                self.collection_details.get().unwrap()
            }
            Some(value) => value,
        };
        match collections.get(collection) {
            None => Err(ProviderError::CollectionNotFound(collection.to_string())),
            Some(value) => Ok(value),
        }
    }

    /// Obtain the information details [`RepositoryDetails`] of the provider's
    /// repository.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository. The `ProviderError` contains the actual error
    /// [`ProviderSqlite3Error`], which usually indicates there was a SQLite3 error.
    ///
    /// # Examples
    ///
    /// ```
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_provider::LocalisationProviderTrait;
    /// use i18n_core::LanguageTagRegistry;
    /// use std::rc::Rc;
    /// use std::error::Error;
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     let path = "./l10n/";
    ///     let registry = Rc::new(LanguageTagRegistry::default());
    ///     let provider = LocalisationProviderSqlite3::try_new(
    ///         path,
    ///         &registry,
    ///         false,
    ///         false,
    ///     )?;
    ///     let details = provider.repository_details()?;
    ///     assert_eq!(details.language, registry.normalise("en-ZA")?, "Should be en-ZA.");
    ///     assert_eq!(details.languages.iter().count(), 3, "Should be 3 languages");
    ///     assert_eq!(details.total_strings, 44, "Should be 44 strings for repository");
    ///     assert_eq!(details.collections.iter().count(), 2, "Should be 2 collections");
    ///     assert_eq!(details.contributors.iter().count(), 2, "Should be contributors");
    ///     Ok(())
    /// }
    /// ```
    fn repository_details(&self) -> Result<&RepositoryDetails, ProviderError> {
        #[cfg(feature = "log")]
        debug!("Getting repository details.");

        match self.repository_details.get() {
            None => {
                if self.use_database_cache {
                    self.retrieve_cache()?;
                } else {
                    self.build_cache()?;
                }
                Ok(self.repository_details.get().unwrap())
            }
            Some(value) => Ok(value),
        }
    }

    /// Obtain the repository's primary language.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository. The `ProviderError` contains the actual error
    /// [`ProviderSqlite3Error`], which usually indicates there was a SQLite3 error.
    fn repository_language(&self) -> Result<RefCount<String>, ProviderError> {
        Ok(RefCount::clone(&self.language))
    }

    /// Obtain a list of language tags found in the repository.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository. The `ProviderError` contains the actual error
    /// [`ProviderSqlite3Error`], which usually indicates there was a SQLite3 error.
    fn languages(&self) -> Result<&Vec<RefCount<String>>, ProviderError> {
        Ok(&self.languages)
    }
}

#[allow(clippy::too_many_arguments)]
fn get_strings(
    registry: &RefCount<LanguageTagRegistry>,
    canonicalise: bool,
    collection: &str,
    identifier: &str,
    mut strings: Vec<(String, RefCount<String>)>,
    statement: &mut CachedStatement<'_>,
    exact: bool,
    mut tag: String,
) -> Result<Vec<(String, RefCount<String>)>, ProviderError> {
    while !tag.is_empty() {
        if !exact {
            tag.push('%');
        }
        let mut rows = match statement.query([identifier, tag.as_str(), collection]) {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        };
        while let Some(row) = match rows.next() {
            Ok(value) => value,
            Err(error) => {
                return Err(ProviderError::Custom(RefCount::new(Box::new(
                    ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                ))));
            }
        } {
            let string: String = match row.get(0) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            };
            let tag_raw: String = match row.get(1) {
                Ok(value) => value,
                Err(error) => {
                    return Err(ProviderError::Custom(RefCount::new(Box::new(
                        ProviderSqlite3Error::Sqlite3(RefCount::new(error)),
                    ))));
                }
            };
            let language = if canonicalise {
                registry.canonicalise(string.as_str())?
            } else {
                registry.normalise(tag_raw.as_str())?
            };
            strings.push((string, language));
        }
        if !strings.is_empty() {
            #[cfg(feature = "log")]
            debug!("Found at least 1 string from '{}.sqlite3'.", collection,);

            return Ok(strings);
        }
        tag = match tag.rsplit_once('-') {
            None => String::new(),
            Some(value) => value.0.to_owned(),
        };
    }
    Ok(strings)
}
