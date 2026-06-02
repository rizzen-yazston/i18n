// This file is part of `i18n_provider_sqlite3-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_provider_sqlite3-rizzen-yazston` crate.

//! Welcome to the **`i18n_provider_sqlite3`** crate of the
//! *Internationalisation* (i18n) project.
//!
//! This crate consists of these modules:
//!
//! * `editor`: Additional functionality for localisation editors,
//!
//! * [`error`]: Contains the error enum for the SQLite3 provider,
//!
//! * [`provider`]: The provider implementation using SQLite3 for the data
//!   store,
//!
//! * [`schema`]: Contains the database schema and query functions.
//!
//! # Features
//!
//! Available features for `i18n_provider_sqlite3` crate:
//!
//! * `editor`: To provide additional functionality for localisation editors.
//!
//! * `log`: To provide some logging information.
//!
//! * `sync`: Allow the use of Rust's concurrency capabilities. Use of `Arc`
//!   and `Mutex` instead of `Rc` and `RefCell`.
//!
//! # Modules
//!
//! ## `provider`: SQLite3 provider for localisation strings.
//!
//! This crate implements [`LocalisationProviderTrait`] using SQLite3 as the
//! data store for localisation strings. The `LocalisationProviderSqlite3`
//! instance stores the directory path internally; there may be multiple
//! `LocalisationProviderSqlite3` instances, each having a different directory
//! path. An application can have multiple data stores for both application
//! localisation strings and data-package localisation strings.
//!
//! ### Examples
//!
//! ```
//! use i18n_provider_sqlite3::LocalisationProviderSqlite3;
//! use i18n_provider::LocalisationProviderTrait;
//! use i18n_core::LanguageTagRegistry;
//! use std::rc::Rc;
//! use std::error::Error;
//!
//! fn main() -> Result<(), Box<dyn Error>> {
//!     let path = "./l10n/";
//!     let registry = Rc::new( LanguageTagRegistry::default() );
//!     let tag = registry.normalise( "en" )?;
//!     let provider = LocalisationProviderSqlite3::try_new(
//!         path,
//!         &registry,
//!         false,
//!         false,
//!     )?;
//!     let strings = provider.messages(
//!         "i18n_provider_sqlite3",
//!         "path_conversion",
//!         &tag,
//!     )?;
//!     assert_eq!( strings.len(), 1, "There should be 1 string." );
//!     assert_eq!( strings[ 0 ].0.as_str(), "Conversion to {`PathBuf`} error.", "Not correct string." );
//!     assert_eq!( strings[ 0 ].1.as_str(), "en-ZA", "Must be en-ZA." );
//!     Ok( () )
//! }
//! ```
//!
//! # Localisation SQLite3 templates
//!
//! Can find the templates `all_in_one.sqlite3` and component
//! `application.sqlite3` for the application in the `l10n` directory.

#[cfg(doc)]
use std::sync::{Arc, Mutex};

#[cfg(doc)]
use std::rc::Rc;

#[cfg(doc)]
use std::cell::RefCell;

#[cfg(doc)]
use i18n_provider::LocalisationProviderTrait;

pub mod provider;
pub use provider::*;
pub mod error;
pub use error::*;
pub mod schema;
pub use schema::*;

#[cfg(feature = "editor")]
pub mod editor;
#[cfg(feature = "editor")]
pub use editor::*;
