// This file is part of `i18n_extra-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_extra-rizzen-yazston` crate.

//! Welcome to the **`i18n_extra`** crate of the *Internationalisation* (i18n)
//! project.
//!
//! This crate consists of these modules:
//!
//! * [`script`]: Simple enum types for script text flow directions,
//!
//! # Features
//!
//! Available features for `i18n_core` crate:
//!
//! * `icu_locale_extend`: Use the more detailed ICU4X information structs,
//!   types, and methods.
//!
//! # Modules
//!
//! ## `script`: Script information.
//!
//! This module expands the ICU4X [`Direction`] enum that only supports the
//! grapheme flow direction within a line of text.
//!
//! Simple enum types for text flow directions of various scripts. All
//! line-by-line written scripts are supported, that is, arranging text into
//! lines of words (most alphabets) or symbols (pictographic) with a specific
//! direction of the lines on a page of text, while the graphemes within the
//! line have a specific direction (or reversing direction on alternating lines
//! for boustrophedonically scripts).
//!
//! Contains compiled data for over 200 scripts listed in the ISO 15924.
//!
//! [ICU4X]: https://github.com/unicode-org/icu4x

#[cfg(doc)]
use icu_locale::Direction;

pub mod script;
pub use script::*;
