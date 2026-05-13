// This file is part of `i18n_localiser-rizzen-yazston` crate.
//
// For the terms of use, please see the file called LICENSE-BSD-3-Clause at
// the top level of the `i18n_localiser-rizzen-yazston` crate.

//! Welcome to the **`i18n_localiser`** crate of the *Internationalisation*
//! (i18n) project.
//!
//! This crate consists of five modules:
//!
//! * [`command`]: Contains the command registry,
//!
//! * [`error`]: Contains the error enums for other modules,
//!
//! * [`formatter`]: The actual string formatter of the localiser,
//!
//! * [`localiser`]: Contains the localiser,
//!
//! * `tree` \[Private\]: Simple tagged string type.
//!
//! # Features
//!
//! Available features for `i18n_localiser` crate:
//!
//! * `editor`: To provide additional functionality for localisation editors.
//!
//! * `icu_blob`: Allow for instances of `BlobDataProvider` to be used in
//!   various ICU4X components that support [`BufferProvider`]. An alternative
//!   provider when the internal data of ICU4X components is insufficient for a
//!   particular use case.
//!
//! * `icu_compiled_data` \[default\]: Allow for the internal data of the
//!   various ICU4X components.
//!
//! * `icu_extended`: Use the more detailed ICU information structs, types, and
//!   methods.
//!
//! * `icu_fs`: Allow for instances of `FsDataProvider` to be used in various
//!   ICU4X components that support `BufferProvider`. An alternative provider
//!   when the internal data of ICU4X components is insufficient for a
//!   particular use case.
//!
//! * `log`: To provide some logging information.
//!
//! * `sync`: Allow the use of Rust's concurrency capabilities. Use of `Arc`
//!   and `Mutex` instead of `Rc` and `RefCell`.
//!
//! * `experimental`: Allow using ICU4X experimental crate. Currently, only
//!   `Duration` is implemented for this crate.
//!
//! # Modules
//!
//! ## `command`: User-defined commands registry
//!
//! This module contains the command registry for user-defined functions.
//!
//! The module also contains two example commands.
//!
//! ## `formatter`: The Formatter
//!
//! The `Formatter` is the formatter state created by parsing a pattern string
//! and is used to create localised strings for the provided placeholder values.
//!
//! ## `localiser`: The Localiser
//!
//! A localiser that connects to a localisation string data store to obtain
//! strings for the specified language using a string identifier, and formatting
//! the string to replace any placeholders within the string with the provided
//! values.
//!
//! The localiser can cache retrieved strings after parsing the string for
//! placeholder replacement.
//!
//! The localiser uses all the other component crates that make up the `i18n`
//! project. Ideally, one only needs to use the meta crate `i18n`, as it
//! includes all the crates, including this `i18n_localiser` crate.
//!
//! ### Examples
//!
//! ```
//! use i18n_lexer::IcuDataProvider;//{IcuDataProvider, DataProvider};
//! use i18n_utility::{PlaceholderValue, LanguageTagRegistry};
//! use i18n_provider_sqlite3::LocalisationProviderSqlite3;
//! use i18n_localiser::{
//!     Localiser, CommandRegistry, script::DataProvider, LocaliserPreferences,
//! };
//! use icu_locale::LocaleExpander;
//! use std::collections::HashMap;
//! use std::rc::Rc;
//! use std::error::Error;
//!
//! fn main() -> Result<(), Box<dyn Error>> {
//!     let icu_data_provider = Rc::new(IcuDataProvider::Internal, /*try_new(/*DataProvider::Internal*/)?*/);
//!     let language_tag_registry = Rc::new(LanguageTagRegistry::default());
//!     let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
//!         "./l10n/",
//!         &language_tag_registry,
//!         false,
//!     )?);
//!     let command_registry = Rc::new(CommandRegistry::new());
//!     let script_data_provider = Rc::new(DataProvider::new());
//!     let locale_expander = Rc::new(LocaleExpander::new_extended());
//!     let preferences = Rc::new(LocaliserPreferences::default());
//!     let mut message_system = Localiser::try_new(
//!         &Rc::new(localisation_provider),
//!         &icu_data_provider,
//!         &language_tag_registry,
//!         //Box::new(localisation_provider),
//!         &command_registry,
//!         &script_data_provider,
//!         &locale_expander,
//!         &preferences,
//!         /*
//!         true,
//!         true,
//!         "en-ZA",
//!         */
//!     )?;
//!     //let tag = language_tag_registry.tag("en-ZA").expect("Failed to normalise language tag.");
//!     let mut values = HashMap::<String, PlaceholderValue>::new();
//!     values.insert(
//!         "collection".to_string(),
//!         PlaceholderValue::String("i18n_localiser".to_string())
//!     );
//!     values.insert(
//!         "identifier".to_string(),
//!         PlaceholderValue::String("string_not_found".to_string())
//!     );
//!     values.insert(
//!         "language_tag".to_string(),
//!         PlaceholderValue::String("en-ZA".to_string())
//!     );
//!     values.insert(
//!         "fallback".to_string(),
//!         PlaceholderValue::String("true".to_string())
//!     );
//!     let lstring = message_system.format(
//!         "i18n_localiser",
//!         "string_not_found",
//!         &values,
//!         /*
//!         &tag,
//!         None,
//!         None
//!         */
//!     )?;
//!     assert_eq!(
//!         lstring.0.as_str(),
//!         "No string was found for the collection ‘i18n_localiser’ with identifier ‘string_not_found’ for the \
//!             language tag ‘en-ZA’. Fallback was used: True.",
//!         "Check placeholder values."
//!     );
//!     Ok(())
//! }
//! ```
//!
//! ## `tree`: Tree (Private)
//!
//! A custom tree that is used internally by the formatter. Parsing the
//! provided string creates the tree, then using it to create the formatter
//! state, which in turn creates the formatted, localised string from the
//! provided placeholder values.
//!
//! See `message strings.asciidoc` in `docs` of `i18n_lexer` crate for the
//! message formatting specification.
//!
//! [`BufferProvider`]: https://docs.rs/icu_provider/1.2.0/icu_provider/buf/trait.BufferProvider.html

#[cfg(doc)]
use std::sync::{Arc, Mutex};

#[cfg(doc)]
use std::rc::Rc;

#[cfg(doc)]
use std::cell::RefCell;

pub mod error;
pub use error::*;
pub mod formatter;
pub use formatter::*;
pub mod localiser;
pub use localiser::*;
pub(crate) mod tree;
pub(crate) use tree::*;
pub mod command;
pub use command::*;
pub mod script;
pub use script::*;
