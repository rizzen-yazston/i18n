// This file is part of `i18n_core-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_core-rizzen-yazston` crate.

//! Welcome to the **`i18n_core`** crate of the *Internationalisation* (i18n)
//! project.
//!
//! This crate consists of these modules:
//!
//! * [`error`]: Contains the error enum for the language registry,
//!
//! * [`language`]: Registry of language tags with ICU4X's
//!   [`LanguageIdentifier`] or [`Locale`] instances,
//!
//! * [`tagged_string`]: Simple tagged string type,
//!
//! * [`traits`]: Traits for localisation of structs and enums,
//!
//! * [`types`]: Simple struct and enum types.
//!
//! # Features
//!
//! Available features for `i18n_core` crate:
//!
//! * `icu_locale_extend`: Use the more detailed ICU information structs, types, and
//!   methods.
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
//! ## `error`: Various error types.
//!
//! These error types for the various modules of this create.
//!
//! ## `icu`: Unified ICU4X provider.
//!
//! Unified provider for ICU4X data providers.
//!
//! ## `language`: Registry for language tags and ICU4X locale type instances.
//!
//! Registry for holding the __well-formed__ [BCP 47 Language Tag] strings,
//! canonicalised strings (__valid__ and __canonical__) and the `ICU4X`
//! [`LanguageIdentifier`] or [`Locale`] (using the Cargo feature
//! `icu_locale_extend`) instances.
//!
//! The purpose of the registry is to reduce the need to parse language tags
//! repeatedly by storing the __well-formed__ language tag against the requested
//! language tag.
//!
//! Either the [`icu_locale`] crate or the `icu` meta-crate provides the
//! `LanguageIdentifier` or `Locale` type. These two crates are part of the
//! [ICU4X] project developed by the [Unicode Consortium].
//!
//! Note: ICU4X no longer supports normalising of the underscore (`_`) and will
//! result in an ICU4X parsing error. However, the language tag registry will
//! convert underscores to hyphens (`-`) by setting `underscore: Some(true)` in
//! [`LanguageTagRegistryPreferences`] and passing the preferences to
//! [`LanguageTagRegistry::new_with_preferences()`].
//!
//! When enabling the `sync` Cargo feature, the compiler will use [`Arc`]
//! instead of [`Rc`] for the return types and parameters of various functions
//! that use reference-counted types.
//!
//! ### Examples
//!
//! ```
//! use std::rc::Rc;
//! use i18n_core::LanguageTagRegistry;
//!
//! let mut registry = LanguageTagRegistry::default();
//! let result = registry.normalise("en-ZA")
//!     .expect("Failed to parse language tag.");
//! let tags = registry.list_normalised().iter().count();
//!
//! assert_eq!(
//!     result.as_str(),
//!     "en-ZA",
//!     "Did not parse en-ZA to en-ZA BCP 47 format."
//! );
//! assert_eq!(tags, 1, "Supposed to be 1 entries: en-ZA.")
//! ```
//!
//! ## `tagged_string`: Tagged string.
//!
//! The immutable `TaggedString` type that associates an identifier tag
//! ([`Rc`]`<`[`String`]`>` or [`Arc`]`<String>`) to a text string (`String`).
//!
//! In the context of the `i18n` project, the identifier tag needs to be a
//! [BCP 47 Language Tag] string.
//!
//! ### Examples
//!
//! ```
//! use i18n_core::{TaggedString, LanguageTagRegistry};
//!
//! let registry = LanguageTagRegistry::default();
//! let string = "This is a test string.";
//! let tag = registry.normalise("en-ZA")
//!     .expect("Failed to normalise language tag.");
//! let tagged_string = TaggedString::new(string, &tag);
//! assert_eq!(tagged_string.as_str(), string, "String failed.");
//! assert_eq!(tagged_string.tag(), &tag, "Language tag failed.");
//! ```
//!
//! ## `traits`: Traits for localisation of structs and enums.
//!
//! These traits allow for localisation of structs and enums, typically error
//! types.
//!
//! ## `types`: Simple struct and enum types.
//!
//! Various types that would cause cyclic dependencies of crates are placed here
//! instead of their respective crates.
//!
//! [ICU4X]: https://github.com/unicode-org/icu4x
//! [Unicode Consortium]: https://home.unicode.org/
//! [BCP 47 Language Tag]: https://www.rfc-editor.org/rfc/bcp/bcp47.txt

#[cfg(doc)]
use icu_locale::Locale;

#[cfg(doc)]
use icu_locale::LanguageIdentifier;

#[cfg(doc)]
use std::sync::{Arc, Mutex};

#[cfg(doc)]
use std::rc::Rc;

#[cfg(doc)]
use std::cell::RefCell;

pub mod tagged_string;
pub use tagged_string::*;
pub mod language;
pub use language::*;
pub mod types;
pub use types::*;
pub mod traits;
pub use traits::*;
pub mod error;
pub use error::*;
pub mod icu;
pub use icu::*;
