// This file is part of `i18n_lexer-rizzen-yazston` crate.

// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_lexer-rizzen-yazston` crate.

#[cfg(doc)]
use crate::{IcuData, LexerIterator};

use i18n_core::{LocalisationData, LocalisationErrorTrait, LocalisationTrait, PlaceholderValue};

#[cfg(feature = "icu_buffer")]
use icu_provider::DataError;

#[cfg(all(doc, not(feature = "icu_buffer")))]
use icu_provider::DataError;

use core::fmt::{Display, Formatter, Result};
use std::{
    collections::HashMap,
    error::Error, // Experimental in `core` crate.
};

/// The `IcuError` type for the [`IcuData`].
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum IcuError {
    #[cfg(feature = "icu_buffer")]
    /// Wraps the ICU4X [`DataError`].
    ///
    /// __Enabled with the `buffer` Cargo feature.__
    Data(DataError),

    /// Indicates no ICU4X provider for `GraphemeClusterSegmenter`.
    Grapheme,

    /// Indicates no ICU4X provider for `Pattern_Syntax` properties.
    Syntax,

    /// Indicates no ICU4X provider for `Pattern_White_Space` properties.
    WhiteSpace,
}

impl LocalisationErrorTrait for IcuError {}

impl LocalisationTrait for IcuError {
    fn localisation_data(&self) -> LocalisationData {
        let type_string = PlaceholderValue::String("IcuError".to_string());
        match self {
            #[cfg(feature = "icu_buffer")]
            IcuError::Data(error) => {
                // Currently no localisation is available for this error type: DataError.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Data".to_string()),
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

            IcuError::Grapheme => {
                let message = LocalisationData {
                    collection: "i18n_icu".to_string(),
                    identifier: "grapheme".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Grapheme".to_string()),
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
            IcuError::Syntax => {
                let message = LocalisationData {
                    collection: "i18n_icu".to_string(),
                    identifier: "syntax".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Syntax".to_string()),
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
            IcuError::WhiteSpace => {
                let message = LocalisationData {
                    collection: "i18n_icu".to_string(),
                    identifier: "white_space".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("WhiteSpace".to_string()),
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

impl Display for IcuError {
    fn fmt(&self, formatter: &mut Formatter) -> Result {
        match self {
            #[cfg(feature = "icu_buffer")]
            IcuError::Data(error) => {
                write!(formatter, "IcuError::Data: [{}].", error)
            }

            IcuError::Grapheme => write!(
                formatter,
                "No data provider is available for the ‘GraphemeClusterSegmenter’."
            ),
            IcuError::Syntax => write!(
                formatter,
                "No data provider is available for the ‘Pattern_Syntax’."
            ),
            IcuError::WhiteSpace => write!(
                formatter,
                "No data provider is available for the ‘Pattern_White_Space’."
            ),
        }
    }
}

// Source is embedded in the enum value.
impl Error for IcuError {}

#[cfg(feature = "icu_buffer")]
impl From<DataError> for IcuError {
    fn from(error: DataError) -> IcuError {
        IcuError::Data(error)
    }
}

/// The `LexerError` type for the [`LexerIterator`].
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum LexerError {
    /// Indicates that no grammar syntax was supplied.
    NoGrammar,

    /// Indicates an empty string was supplied.
    EmptyString,
}

impl LocalisationErrorTrait for LexerError {}

impl LocalisationTrait for LexerError {
    fn localisation_data(&self) -> LocalisationData {
        let type_string = PlaceholderValue::String("LexerError".to_string());
        match self {
            LexerError::NoGrammar => {
                let message = LocalisationData {
                    collection: "i18n_lexer".to_string(),
                    identifier: "no_grammar_syntax".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("NoGrammar".to_string()),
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
            LexerError::EmptyString => {
                let message = LocalisationData {
                    collection: "i18n_lexer".to_string(),
                    identifier: "empty_string".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("EmptyString".to_string()),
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

impl Display for LexerError {
    fn fmt(&self, formatter: &mut Formatter) -> Result {
        match self {
            LexerError::NoGrammar => write!(
                formatter,
                "LexerError::NoGrammar: No grammar syntax characters was supplied.",
            ),
            LexerError::EmptyString => write!(
                formatter,
                "LexerError::EmptyString: Empty string was supplied.",
            ),
        }
    }
}

impl Error for LexerError {}
