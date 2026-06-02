// This file is part of `i18n_core-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_core-rizzen-yazston` crate.

#![allow(unexpected_cfgs)]

use crate::{LocalisationData, LocalisationErrorTrait, LocalisationTrait, PlaceholderValue};
use core::fmt::{Display, Formatter, Result};
use icu_locale::ParseError;
use std::{
    collections::HashMap,
    error::Error, // Experimental in `core` crate.
};

/// The `LanguageTagRegistryError` enum for errors originating from
/// `LanguageTagRegistryError`.
#[derive(Debug, PartialEq, Clone)]
#[non_exhaustive]
pub enum LanguageTagRegistryError {
    /// Wraps the ICU's `ParserError`.
    IcuLanguageTagError(ParseError),
}

impl LocalisationErrorTrait for LanguageTagRegistryError {}

impl LocalisationTrait for LanguageTagRegistryError {
    fn localisation_data(&self) -> LocalisationData {
        let type_string = PlaceholderValue::String("LanguageTagRegistryError".to_string());
        match self {
            LanguageTagRegistryError::IcuLanguageTagError(error) => {
                // Currently no localisation is available for this error type: ParserError.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("IcuLanguageTagError".to_string()),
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
        }
    }
}

impl Display for LanguageTagRegistryError {
    fn fmt(&self, formatter: &mut Formatter) -> Result {
        match self {
            LanguageTagRegistryError::IcuLanguageTagError(error) => {
                write!(
                    formatter,
                    "LanguageTagRegistryError::IcuLanguageError: [{}].",
                    error
                )
            }
        }
    }
}

// Source is embedded in the enum value.
impl Error for LanguageTagRegistryError {}

impl From<ParseError> for LanguageTagRegistryError {
    fn from(error: ParseError) -> LanguageTagRegistryError {
        LanguageTagRegistryError::IcuLanguageTagError(error)
    }
}
