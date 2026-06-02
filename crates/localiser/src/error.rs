// This file is part of `i18n_localiser-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_localiser-rizzen-yazston` crate.

#[cfg(doc)]
use crate::{CommandRegistry, Localiser};

use crate::{NodeType, ParserState};
use fixed_decimal::LimitError;
use i18n_core::{
    LanguageTagRegistryError, LocalisationData, LocalisationErrorTrait, LocalisationTrait,
    PlaceholderValue,
};
use i18n_lexer::LexerError;
use i18n_provider::ProviderError;
use icu_datetime::DateTimeFormatterLoadError as DateTimeError;

#[cfg(feature = "experimental")]
use icu_experimental::duration::DurationFormatterOptionsError;

use icu_locale::ParseError as IcuParserError;
use icu_provider::DataError;
use std::{
    collections::HashMap,
    error::Error, // Experimental in `core` crate.
};

#[cfg(not(feature = "sync"))]
use std::rc::Rc as RefCount;

#[cfg(feature = "sync")]
#[cfg(target_has_atomic = "ptr")]
use std::sync::Arc as RefCount;

use core::fmt::{Display, Formatter, Result};

/// The `TreeError` type for the `Tree`.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum TreeError {
    /// Wraps a custom error.
    Lexer(LexerError),

    /// Indicates the string came to an abrupt end, usually in a pattern.
    EndedAbruptly,

    /// Indicates the token is unexpected in the pattern.
    InvalidToken(ParserState, usize, String),

    /// Indicates the pattern identifier is a duplicate.
    ///
    /// Parameter is __placeholder__.
    UniquePattern(String),

    /// Indicates consecutive number sign characters found.
    ///
    /// Parameter is __position__.
    MultiNumberSign(usize),

    /// Indicates there is a duplicated named string identifier.
    ///
    /// Parameter is __named string__.
    UniqueNamed(String),
}

impl LocalisationErrorTrait for TreeError {}

impl LocalisationTrait for TreeError {
    fn localisation_data(&self) -> LocalisationData {
        let type_string = PlaceholderValue::String("TreeError".to_string());
        match self {
            TreeError::Lexer(error) => {
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("LexerError".to_string()),
                );
                values.insert(
                    "error".to_string(),
                    PlaceholderValue::LocalisationData(error.localisation_data()),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum_embedded".to_string(),
                    values: Some(values),
                }
            }
            TreeError::EndedAbruptly => {
                let message = LocalisationData {
                    collection: "i18n_pattern".to_string(),
                    identifier: "string_ended_abruptly".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("EndedAbruptly".to_string()),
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
            TreeError::InvalidToken(state, position, token) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "state".to_string(),
                    PlaceholderValue::String(state.to_string()),
                );
                message_values.insert(
                    "position".to_string(),
                    PlaceholderValue::Unsigned(*position as u128),
                );
                message_values.insert("token".to_string(), PlaceholderValue::String(token.clone()));
                let message = LocalisationData {
                    collection: "i18n_pattern".to_string(),
                    identifier: "invalid_token".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("InvalidToken".to_string()),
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
            TreeError::UniquePattern(identifier) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "identifier".to_string(),
                    PlaceholderValue::String(identifier.clone()),
                );
                let message = LocalisationData {
                    collection: "i18n_pattern".to_string(),
                    identifier: "unique_pattern".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("UniquePattern".to_string()),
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
            TreeError::MultiNumberSign(position) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "position".to_string(),
                    PlaceholderValue::Unsigned(*position as u128),
                );
                let message = LocalisationData {
                    collection: "i18n_pattern".to_string(),
                    identifier: "multi_number_sign".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("MultiNumberSign".to_string()),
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
            TreeError::UniqueNamed(identifier) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "identifier".to_string(),
                    PlaceholderValue::String(identifier.clone()),
                );
                let message = LocalisationData {
                    collection: "i18n_pattern".to_string(),
                    identifier: "unique_named".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("UniqueNamed".to_string()),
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

impl Display for TreeError {
    fn fmt(&self, formatter: &mut Formatter) -> Result {
        match self {
            TreeError::Lexer(error) => write!(formatter, "TreeError::LexerError: [{}].", error),
            TreeError::EndedAbruptly => write!(
                formatter,
                "TreeError::EndedAbruptly: The string ended abruptly."
            ),
            TreeError::InvalidToken(state, position, token) => write!(
                formatter,
                "TreeError::InvalidToken: In the parser state ‘{}’ an invalid token ‘{}’ was found \
                at the position {} of the string.",
                state, token, position
            ),
            TreeError::UniquePattern(identifier) => write!(
                formatter,
                "TreeError::UniquePattern: Pattern identifiers must be unique. The identifier ‘{}’ \
                already exists.",
                identifier
            ),
            TreeError::MultiNumberSign(position) => write!(
                formatter,
                "TreeError::MultiNumberSign: Found sequential number signs at the position {} of \
                the string.",
                position
            ),
            TreeError::UniqueNamed(identifier) => write!(
                formatter,
                "TreeError::UniqueNamed: Named substrings must have unique identifiers. The \
                identifier ‘{}’ already exists.",
                identifier
            ),
        }
    }
}

impl Error for TreeError {}

impl From<LexerError> for TreeError {
    fn from(error: LexerError) -> TreeError {
        TreeError::Lexer(error)
    }
}

/// The `CommandError` type for the [`CommandRegistry`].
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum CommandError {
    /// Wraps a custom error, for custom commands returning errors not of this enum.
    Custom(RefCount<Box<dyn LocalisationErrorTrait>>),

    /// Indicates the command is already present in the command registry.
    ///
    /// Parameter is __command__.
    AlreadyExists(String),

    /// Indicates the command registry does not contain the command.
    ///
    /// Parameter is __command__.
    NotFound(String),

    /// Indicates a parameter is missing for the command.
    ///
    /// Parameters are __command__ and __parameter number__.
    ParameterMissing(String, usize),

    /// Indicates the command's parameter has incorrect type.
    ///
    /// Parameters are __command__ and __parameter number__.
    InvalidType(String, usize),
}

impl LocalisationErrorTrait for CommandError {}

impl LocalisationTrait for CommandError {
    fn localisation_data(&self) -> LocalisationData {
        let type_string = PlaceholderValue::String("CommandError".to_string());
        match self {
            CommandError::Custom(error) => {
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Registry".to_string()),
                );
                values.insert(
                    "error".to_string(),
                    PlaceholderValue::LocalisationData(error.localisation_data()),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum_embedded".to_string(),
                    values: Some(values),
                }
            }
            CommandError::AlreadyExists(command) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "command".to_string(),
                    PlaceholderValue::String(command.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_pattern".to_string(),
                    identifier: "already_exists".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("AlreadyExists".to_string()),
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
            CommandError::NotFound(command) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "command".to_string(),
                    PlaceholderValue::String(command.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_pattern".to_string(),
                    identifier: "command_not_found".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("NotFound".to_string()),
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
            CommandError::ParameterMissing(command, index) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "command".to_string(),
                    PlaceholderValue::String(command.to_string()),
                );
                message_values.insert(
                    "index".to_string(),
                    PlaceholderValue::Unsigned(*index as u128),
                );
                let message = LocalisationData {
                    collection: "i18n_pattern".to_string(),
                    identifier: "parameter_missing".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("ParameterMissing".to_string()),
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
            CommandError::InvalidType(command, index) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "command".to_string(),
                    PlaceholderValue::String(command.to_string()),
                );
                message_values.insert(
                    "index".to_string(),
                    PlaceholderValue::Unsigned(*index as u128),
                );
                let message = LocalisationData {
                    collection: "i18n_pattern".to_string(),
                    identifier: "invalid_type".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("InvalidType".to_string()),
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

impl Display for CommandError {
    fn fmt(&self, formatter: &mut Formatter) -> Result {
        match self {
            CommandError::Custom(error) => {
                write!(formatter, "CommandError::Custom: [{}].", error)
            }
            CommandError::AlreadyExists(command) => write!(
                formatter,
                "CommandError::AlreadyExists: The command ‘{}’ already exists in the \
                CommandRegistry.",
                command
            ),
            CommandError::NotFound(command) => write!(
                formatter,
                "CommandError::NotFound: The command ‘{}’ was not found in the \
                CommandRegistry.",
                command
            ),
            CommandError::ParameterMissing(command, index) => write!(
                formatter,
                "CommandError::ParameterMissing: The parameter number {} is missing for the \
                command ‘{}’.",
                index, command
            ),
            CommandError::InvalidType(command, index) => write!(
                formatter,
                "CommandError::InvalidType: The parameter number {} has invalid type for the \
                command ‘{}’.",
                index, command
            ),
        }
    }
}

impl Error for CommandError {}

/// The `LocaliserError` type for the [`Localiser`].
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum LocaliserError {
    /// Wraps the ``LanguageTagRegistry`'s [`LanguageTagRegistryError`].
    LanguageTagRegistry(LanguageTagRegistryError),

    /// Wraps the pattern `Formatter`'s [`FormatterError`]
    Formatter(FormatterError),

    /// Wraps the `LocalisationProviderTrait`'s [`ProviderError`].
    Provider(ProviderError),

    /// Indicates the localisation repository does not contain the message string.
    ///
    /// Parameters are __collection__, __identifier__, __language_tag__, and
    /// __fallback__.
    StringNotFound(String, String, String, bool),

    /// Indicates an error occurred when accessing the internal cache.
    ///
    /// Parameters are __collection__ and __identifier__.
    CacheEntry(String, String),

    /// Indicates the program should never reach this matching branch. A serious
    /// flaw with using the library incorrectly.
    NeverReached,
}

impl LocalisationErrorTrait for LocaliserError {}

impl LocalisationTrait for LocaliserError {
    fn localisation_data(&self) -> LocalisationData {
        let type_string = PlaceholderValue::String("LocaliserError".to_string());
        match self {
            LocaliserError::LanguageTagRegistry(error) => {
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("LanguageTagRegistry".to_string()),
                );
                values.insert(
                    "error".to_string(),
                    PlaceholderValue::LocalisationData(error.localisation_data()),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum_embedded".to_string(),
                    values: Some(values),
                }
            }
            LocaliserError::Formatter(error) => {
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Formatter".to_string()),
                );
                values.insert(
                    "error".to_string(),
                    PlaceholderValue::LocalisationData(error.localisation_data()),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum_embedded".to_string(),
                    values: Some(values),
                }
            }
            LocaliserError::Provider(error) => {
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Provider".to_string()),
                );
                values.insert(
                    "error".to_string(),
                    PlaceholderValue::LocalisationData(error.localisation_data()),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum_embedded".to_string(),
                    values: Some(values),
                }
            }
            LocaliserError::StringNotFound(collection, identifier, language_tag, fallback) => {
                let string = match fallback {
                    true => "true".to_string(),
                    false => "false".to_string(),
                };
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "collection".to_string(),
                    PlaceholderValue::String(collection.clone()),
                );
                message_values.insert(
                    "identifier".to_string(),
                    PlaceholderValue::String(identifier.clone()),
                );
                message_values.insert(
                    "language_tag".to_string(),
                    PlaceholderValue::String(language_tag.clone()),
                );
                message_values.insert("fallback".to_string(), PlaceholderValue::String(string));
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "string_not_found".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("StringNotFound".to_string()),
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
            LocaliserError::CacheEntry(collection, identifier) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "collection".to_string(),
                    PlaceholderValue::String(collection.clone()),
                );
                message_values.insert(
                    "identifier".to_string(),
                    PlaceholderValue::String(identifier.clone()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "cache_entry".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("CacheEntry".to_string()),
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
            LocaliserError::NeverReached => {
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "never_reach".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("NeverReached".to_string()),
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

impl Display for LocaliserError {
    fn fmt(&self, formatter: &mut Formatter) -> Result {
        match self {
            LocaliserError::LanguageTagRegistry(error) => {
                write!(formatter, "LocaliserError::Registry: [{}].", error)
            }
            LocaliserError::Formatter(error) => {
                write!(formatter, "LocaliserError::Formatter: [{}].", error)
            }
            LocaliserError::Provider(error) => {
                write!(formatter, "LocaliserError::Provider: [{}].", error)
            }
            LocaliserError::StringNotFound(collection, identifier, language_tag, fallback) => {
                let string = match fallback {
                    true => "True".to_string(),
                    false => "False".to_string(),
                };
                write!(
                    formatter,
                    "LocaliserError::StringNotFound: No string was found for the collection ‘{}’ \
                    with identifier ‘{}’ for the language tag ‘{}’. Fallback was used: {}.",
                    collection, identifier, language_tag, string,
                )
            }
            LocaliserError::CacheEntry(collection, identifier) => write!(
                formatter,
                "LocaliserError::CacheEntry: Unable to get the string for the collection ‘{}’ with \
                the identifier ‘{}’ as the cache entry requires values for formatting.",
                collection, identifier
            ),
            LocaliserError::NeverReached => write!(
                formatter,
                "LocaliserError::NeverReached: Build error: Should never have \
                reached this match branch."
            ),
        }
    }
}

// Source is embedded in the enum value.
impl Error for LocaliserError {}

impl From<LanguageTagRegistryError> for LocaliserError {
    fn from(error: LanguageTagRegistryError) -> LocaliserError {
        LocaliserError::LanguageTagRegistry(error)
    }
}

impl From<FormatterError> for LocaliserError {
    fn from(error: FormatterError) -> LocaliserError {
        LocaliserError::Formatter(error)
    }
}

impl From<ProviderError> for LocaliserError {
    fn from(error: ProviderError) -> LocaliserError {
        LocaliserError::Provider(error)
    }
}

/// The `FormatterError` type for the [`Formatter`].
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum FormatterError {
    /// Wraps the ``LanguageTagRegistry`'s [`LanguageTagRegistryError`].
    LanguageTagRegistry(LanguageTagRegistryError),

    /// Wraps the crate's localiser error [`LocaliserError`].
    Localiser(Box<LocaliserError>),

    /// Wraps the crate's tree error [`TreeError`].
    Tree(TreeError),

    /// Wraps the ICU4X data error [`DataError`].
    Provider(DataError),

    /// Wraps the ICU4X locale error [`IcuParserError`].
    Locale(IcuParserError),

    /// Wraps the ICU4X decimal error [`LimitError`].
    Decimal(LimitError),

    /// Wraps the ICU4X date time error [`DateTimeError`].
    DateTime(DateTimeError),

    #[cfg(feature = "experimental")]
    /// Wraps the ICU4X duration error [`DurationFormatterOptionsError`].
    ///
    /// __Enabled with the `experimental` Cargo feature.__
    Duration(DurationFormatterOptionsError),

    /// Wraps the `i18n_pattern`'s command error [`CommandError`].
    Command(CommandError),

    /// The provided localisation string contains no grammar syntax characters.
    NoGrammar,

    /// Indicates the token tree did not have a `NodeType::Root` node for the root.
    InvalidRoot,

    /// Indicates the tree node contains no children.
    RetrieveChildren(NodeType),

    /// Indicates the tree node does not contain the expected node.
    NodeNotFound(NodeType),

    /// Indicates the tree node does not contain the first child.
    FirstChild(NodeType),

    /// Indicates the tree node contains no data.
    RetrieveNodeData(NodeType),

    /// Indicates the tree node contains no token.
    RetrieveNodeToken(NodeType),

    /// Indicates  the tree node contains no last child.
    LastChild(NodeType),

    /// Indicates the child of the tree node is invalid.
    InvalidNode(NodeType),

    /// Indicates the message string does not contain the fragment for the
    /// specified named string.
    ///
    /// Parameter is __named string__.
    FragmentNamed(String),

    /// Indicates the message substring for the named string does not contain the
    /// required part.
    ///
    /// Parameters are __????__ and __????__.
    MessageFragment(String, usize),

    /// Indicates the value for the option is invalid.
    ///
    /// Parameters are __value__, __option__ and __keyword__.
    InvalidOptionValue(String, String, String),

    /// Indicates the pattern substring contains an invalid keyword.
    ///
    /// Parameters are __keyword__ and __placeholder__.
    InvalidKeyword(String, String),

    /// Indicates the pattern substring contains no named string identifier.
    ///
    /// Parameters are __named__, __selector__ and __identifier__.
    SelectorNamed(String, String, String),

    /// Indicates the pattern substring is missing the required `other` selector.
    ///
    /// Parameters are __keyword__ and __placeholder__.
    SelectorOther(String, String),

    /// Indicates the tree node contains no children.
    NoChildren(NodeType),

    /// Indicates the pattern substring has an invalid option.
    ///
    /// Parameters are __option__, __keyword__ and __placeholder__.
    InvalidOption(String, String, String),

    /// Indicates the option is a duplicate within the pattern substring.
    ///
    /// Parameters are __option__, __keyword__ and __placeholder__.
    DuplicateOption(String, String, String),

    /// Indicates the pattern substring contains an invalid combination of options.
    ///
    /// Parameters are __builder__, __keyword__ and __placeholder__.
    InvalidOptionsCombination(String, String, String),

    /// Indicates the pattern substring contains an invalid selector.
    ///
    /// Parameters are __selector__, __keyword__ and __placeholder__.
    InvalidSelector(String, String, String),

    /// Indicates the selector is a duplicate within the pattern substring.
    ///
    /// Parameters are __selector__, __keyword__ and __placeholder__.
    DuplicateSelector(String, String, String),

    /// Indicates that the index of the number sign has no formatted string.
    ///
    /// Parameter is __index__.
    NumberSignString(usize),

    /// Indicates that the collected selectors do not contain the index.
    ///
    /// Parameter is __index__.
    SelectorsIndex(usize),

    /// Indicates the selector index is missing the named string.
    ///
    /// Parameters are __named string__ and __index__.
    SelectorsIndexNamed(String, usize),

    /// Indicates the placeholder of the pattern is missing the placeholder value.
    ///
    /// Parameters are __part__ and __placeholder__.
    PlaceholderValue(String, String),

    /// Indicates an invalid value type for the placeholder of the pattern.
    ///
    /// Parameter is __placeholder__.
    InvalidValue(String),

    /// Indicates that the named string identifiers must be unique.
    ///
    /// Parameter is __named string__.
    NamedStringIdentifier(String),

    /// Indicates no ICU4X data provider was provided.
    NoIcuProvider,

    /// Indicates the program should never reach this matching branch. A serious
    /// flaw with using the library incorrectly.
    NeverReached,
}

impl LocalisationErrorTrait for FormatterError {}

impl LocalisationTrait for FormatterError {
    fn localisation_data(&self) -> LocalisationData {
        let type_string = PlaceholderValue::String("FormatterError".to_string());
        match self {
            FormatterError::LanguageTagRegistry(error) => {
                // Currently no localisation is available for this error type: ParserError.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("LanguageTagRegistry".to_string()),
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
            FormatterError::Localiser(error) => {
                // Currently no localisation is available for this error type: ParserError.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Localiser".to_string()),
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
            FormatterError::Tree(error) => {
                // Currently no localisation is available for this error type: ParserError.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Tree".to_string()),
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
            FormatterError::Provider(error) => {
                // Currently no localisation is available for this error type: ParserError.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Provider".to_string()),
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
            FormatterError::Locale(error) => {
                // Currently no localisation is available for this error type: ParserError.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Locale".to_string()),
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
            FormatterError::Decimal(error) => {
                // Currently no localisation is available for this error type: DateTimeError.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Decimal".to_string()),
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
            FormatterError::DateTime(error) => {
                // Currently no localisation is available for this error type: DateTimeError.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("DateTime".to_string()),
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

            #[cfg(feature = "experimental")]
            FormatterError::Duration(error) => {
                // Currently no localisation is available for this error type:
                // ValidatedDurationFormatterOptions.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Duration".to_string()),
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

            FormatterError::Command(error) => {
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Command".to_string()),
                );
                values.insert(
                    "error".to_string(),
                    PlaceholderValue::LocalisationData(error.localisation_data()),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum_embedded".to_string(),
                    values: Some(values),
                }
            }
            FormatterError::InvalidRoot => {
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "invalid_root".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("InvalidRoot".to_string()),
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
            FormatterError::NoGrammar => {
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "no_grammar".to_string(),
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
            FormatterError::RetrieveChildren(node_type) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "node_type".to_string(),
                    PlaceholderValue::String(node_type.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "retrieve_children".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("RetrieveChildren".to_string()),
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
            FormatterError::NodeNotFound(node_type) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "node_type".to_string(),
                    PlaceholderValue::String(node_type.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "node_not_found".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("NodeNotFound".to_string()),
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
            FormatterError::FirstChild(node_type) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "node_type".to_string(),
                    PlaceholderValue::String(node_type.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "first_child".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("FirstChild".to_string()),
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
            FormatterError::RetrieveNodeData(node_type) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "node_type".to_string(),
                    PlaceholderValue::String(node_type.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "retrieve_node_data".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("RetrieveNodeData".to_string()),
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
            FormatterError::RetrieveNodeToken(node_type) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "node_type".to_string(),
                    PlaceholderValue::String(node_type.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "retrieve_node_token".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("RetrieveNodeToken".to_string()),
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
            FormatterError::LastChild(node_type) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "node_type".to_string(),
                    PlaceholderValue::String(node_type.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "last_child".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("LastChild".to_string()),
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
            FormatterError::InvalidNode(node_type) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "node_type".to_string(),
                    PlaceholderValue::String(node_type.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "invalid_node".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("InvalidNode".to_string()),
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
            FormatterError::FragmentNamed(identifier) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "identifier".to_string(),
                    PlaceholderValue::String(identifier.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "fragment_named".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("FragmentNamed".to_string()),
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
            FormatterError::MessageFragment(identifier, index) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "identifier".to_string(),
                    PlaceholderValue::String(identifier.to_string()),
                );
                message_values.insert(
                    "index".to_string(),
                    PlaceholderValue::Unsigned(*index as u128),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "message_fragment".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("MessageFragment".to_string()),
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
            FormatterError::InvalidOptionValue(value, option, keyword) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "value".to_string(),
                    PlaceholderValue::String(value.to_string()),
                );
                message_values.insert(
                    "option".to_string(),
                    PlaceholderValue::String(option.to_string()),
                );
                message_values.insert(
                    "keyword".to_string(),
                    PlaceholderValue::String(keyword.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "invalid_option_value".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("InvalidOptionValue".to_string()),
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
            FormatterError::InvalidKeyword(keyword, placeholder) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "keyword".to_string(),
                    PlaceholderValue::String(keyword.to_string()),
                );
                message_values.insert(
                    "placeholder".to_string(),
                    PlaceholderValue::String(placeholder.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "invalid_keyword".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("InvalidKeyword".to_string()),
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
            FormatterError::SelectorNamed(named, selector, identifier) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "named".to_string(),
                    PlaceholderValue::String(named.to_string()),
                );
                message_values.insert(
                    "selector".to_string(),
                    PlaceholderValue::String(selector.to_string()),
                );
                message_values.insert(
                    "identifier".to_string(),
                    PlaceholderValue::String(identifier.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "selector_named".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("SelectorNamed".to_string()),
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
            FormatterError::SelectorOther(keyword, placeholder) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "keyword".to_string(),
                    PlaceholderValue::String(keyword.to_string()),
                );
                message_values.insert(
                    "placeholder".to_string(),
                    PlaceholderValue::String(placeholder.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "selector_other".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("SelectorOther".to_string()),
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
            FormatterError::NoChildren(node_type) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "node_type".to_string(),
                    PlaceholderValue::String(node_type.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "no_children".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("NoChildren".to_string()),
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
            FormatterError::InvalidOption(option, keyword, placeholder) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "option".to_string(),
                    PlaceholderValue::String(option.to_string()),
                );
                message_values.insert(
                    "keyword".to_string(),
                    PlaceholderValue::String(keyword.to_string()),
                );
                message_values.insert(
                    "placeholder".to_string(),
                    PlaceholderValue::String(placeholder.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "invalid_option".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("InvalidOption".to_string()),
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
            FormatterError::InvalidOptionsCombination(builder, keyword, placeholder) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "builder".to_string(),
                    PlaceholderValue::String(builder.to_string()),
                );
                message_values.insert(
                    "keyword".to_string(),
                    PlaceholderValue::String(keyword.to_string()),
                );
                message_values.insert(
                    "placeholder".to_string(),
                    PlaceholderValue::String(placeholder.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "invalid_option".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("InvalidOptionsCombination".to_string()),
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
            FormatterError::DuplicateOption(option, keyword, placeholder) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "option".to_string(),
                    PlaceholderValue::String(option.to_string()),
                );
                message_values.insert(
                    "keyword".to_string(),
                    PlaceholderValue::String(keyword.to_string()),
                );
                message_values.insert(
                    "placeholder".to_string(),
                    PlaceholderValue::String(placeholder.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "duplicate_option".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("DuplicateOption".to_string()),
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
            FormatterError::InvalidSelector(selector, keyword, placeholder) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "selector".to_string(),
                    PlaceholderValue::String(selector.to_string()),
                );
                message_values.insert(
                    "keyword".to_string(),
                    PlaceholderValue::String(keyword.to_string()),
                );
                message_values.insert(
                    "placeholder".to_string(),
                    PlaceholderValue::String(placeholder.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "invalid_selector".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("InvalidSelector".to_string()),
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
            FormatterError::DuplicateSelector(selector, keyword, placeholder) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "selector".to_string(),
                    PlaceholderValue::String(selector.to_string()),
                );
                message_values.insert(
                    "keyword".to_string(),
                    PlaceholderValue::String(keyword.to_string()),
                );
                message_values.insert(
                    "placeholder".to_string(),
                    PlaceholderValue::String(placeholder.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "duplicate_selector".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("DuplicateSelector".to_string()),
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
            FormatterError::NumberSignString(index) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "index".to_string(),
                    PlaceholderValue::Unsigned(*index as u128),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "number_sign_string".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("NumberSignString".to_string()),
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
            FormatterError::SelectorsIndex(index) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "index".to_string(),
                    PlaceholderValue::Unsigned(*index as u128),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "selectors_index".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("SelectorsIndex".to_string()),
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
            FormatterError::SelectorsIndexNamed(identifier, index) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "identifier".to_string(),
                    PlaceholderValue::String(identifier.to_string()),
                );
                message_values.insert(
                    "index".to_string(),
                    PlaceholderValue::Unsigned(*index as u128),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "selectors_index_named".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("SelectorsIndexNamed".to_string()),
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
            FormatterError::PlaceholderValue(part, placeholder) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "part".to_string(),
                    PlaceholderValue::String(part.to_string()),
                );
                message_values.insert(
                    "placeholder".to_string(),
                    PlaceholderValue::String(placeholder.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "placeholder_value".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("PlaceholderValue".to_string()),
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
            FormatterError::InvalidValue(part) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "part".to_string(),
                    PlaceholderValue::String(part.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "invalid_value".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("InvalidValue".to_string()),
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
            FormatterError::NamedStringIdentifier(identifier) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "identifier".to_string(),
                    PlaceholderValue::String(identifier.to_string()),
                );
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "named_string_identifier".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("NamedStringIdentifier".to_string()),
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
            FormatterError::NoIcuProvider => {
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "no_icu_provider".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("NoIcuProvider".to_string()),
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
            FormatterError::NeverReached => {
                let message = LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "never_reach".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("NeverReached".to_string()),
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

impl Display for FormatterError {
    fn fmt(&self, formatter: &mut Formatter) -> Result {
        match self {
            FormatterError::LanguageTagRegistry(error) => {
                write!(
                    formatter,
                    "FormatterError::LanguageTagRegistry: [{}].",
                    error
                )
            }
            FormatterError::Localiser(error) => {
                write!(formatter, "FormatterError::Localiser: [{}].", error)
            }
            FormatterError::Tree(error) => {
                write!(formatter, "FormatterError::Tree: [{}].", error)
            }
            FormatterError::Provider(error) => {
                write!(formatter, "FormatterError::Provider: [{}].", error)
            }
            FormatterError::Locale(error) => {
                write!(formatter, "FormatterError::Locale: [{}].", error)
            }
            FormatterError::Decimal(error) => {
                write!(formatter, "FormatterError::Decimal: [{}].", error)
            }
            FormatterError::DateTime(error) => {
                write!(formatter, "FormatterError::DateTime: [{}].", error)
            }

            #[cfg(feature = "experimental")]
            FormatterError::Duration(error) => {
                write!(formatter, "FormatterError::Duration: [{}].", error)
            }

            FormatterError::Command(error) => {
                write!(formatter, "FormatterError::Command: [{}].", error)
            }
            FormatterError::NoGrammar => write!(
                formatter,
                "FormatterError::NoGrammar: No grammar syntax characters was found in the provided \
                localisation string."
            ),
            FormatterError::InvalidRoot => write!(
                formatter,
                "FormatterError::InvalidRoot: The tree root must be a ‘Root’ node."
            ),
            FormatterError::RetrieveChildren(node_type) => write!(
                formatter,
                "FormatterError::RetrieveChildren: Failed to retrieve the children for the ‘{}’ \
                node.",
                node_type
            ),
            FormatterError::NodeNotFound(node_type) => write!(
                formatter,
                "FormatterError::NodeNotFound: The expected node ‘{}’ was not found.",
                node_type
            ),
            FormatterError::FirstChild(node_type) => write!(
                formatter,
                "FormatterError::FirstChild: The first child of the ‘{}’ node was not found.",
                node_type
            ),
            FormatterError::RetrieveNodeData(node_type) => write!(
                formatter,
                "FormatterError::RetrieveNodeData: Failed to retrieve the data for the ‘{}’ node.",
                node_type
            ),
            FormatterError::RetrieveNodeToken(node_type) => write!(
                formatter,
                "FormatterError::RetrieveNodeToken: Failed to retrieve the token for the ‘{}’ \
                node.",
                node_type
            ),
            FormatterError::LastChild(node_type) => write!(
                formatter,
                "FormatterError::LastChild: The last child of the ‘{}’ node was not found.",
                node_type
            ),
            FormatterError::InvalidNode(node_type) => write!(
                formatter,
                "FormatterError::InvalidNode: Invalid child node found in the ‘{}’ node.",
                node_type
            ),
            FormatterError::FragmentNamed(identifier) => write!(
                formatter,
                "FormatterError::FragmentNamed: Failed to retrieve the fragment for the named \
                string ‘{}’.",
                identifier
            ),
            FormatterError::MessageFragment(identifier, index) => write!(
                formatter,
                "FormatterError::MessageFragment: Failed to retrieve the fragment ‘{}’ of the \
                message for the named string ‘{}’.",
                identifier, index
            ),
            FormatterError::InvalidOptionValue(value, option, keyword) => write!(
                formatter,
                "FormatterError::InvalidOptionValue: The value ‘{}’ is invalid for the option ‘{}’ \
                for the keyword ‘{}’.",
                value, option, keyword
            ),
            FormatterError::InvalidKeyword(keyword, placeholder) => write!(
                formatter,
                "FormatterError::InvalidKeyword: Invalid keyword ‘{}’ for the placeholder ‘{}’.",
                keyword, placeholder
            ),
            FormatterError::SelectorNamed(named, selector, identifier) => write!(
                formatter,
                "FormatterError::SelectorNamed: The named string identifier ‘{}’ was not found \
                for the selector ‘{}’ of the placeholder ‘{}’.",
                named, selector, identifier
            ),
            FormatterError::SelectorOther(keyword, placeholder) => write!(
                formatter,
                "FormatterError::SelectorOther: The required ‘other’ selector was not found \
                for the keyword ‘{}’ of the placeholder ‘{}’.",
                keyword, placeholder
            ),
            FormatterError::NoChildren(node_type) => write!(
                formatter,
                "FormatterError::NoChildren: No children nodes was found for ‘{}’ node.",
                node_type
            ),
            FormatterError::InvalidOption(option, keyword, placeholder) => write!(
                formatter,
                "FormatterError::InvalidOption: Invalid option ‘{}’ for the keyword ‘{}’ of the \
                placeholder ‘{}’.",
                option, keyword, placeholder
            ),
            FormatterError::InvalidOptionsCombination(builder, keyword, placeholder) => write!(
                formatter,
                "FormatterError::InvalidOptionsCombination: The provided options combination is \
                invalid for the keyword ‘{}’ of the placeholder ‘{}’. The combination error is \
                ‘{}’.",
                keyword, placeholder, builder
            ),
            FormatterError::DuplicateOption(option, keyword, placeholder) => write!(
                formatter,
                "FormatterError::DuplicateOption: Duplicate option ‘{}’ found for the keyword ‘{}’ \
                of the placeholder ‘{}’.",
                option, keyword, placeholder
            ),
            FormatterError::InvalidSelector(selector, keyword, placeholder) => write!(
                formatter,
                "FormatterError::InvalidSelector: Invalid selector ‘{}’ for the keyword ‘{}’ \
                of the placeholder ‘{}’.",
                selector, keyword, placeholder
            ),
            FormatterError::DuplicateSelector(selector, keyword, placeholder) => write!(
                formatter,
                "FormatterError::DuplicateSelector: Duplicate selector ‘{}’ found for the keyword \
                ‘{}’ of the placeholder ‘{}’.",
                selector, keyword, placeholder
            ),
            FormatterError::NumberSignString(index) => write!(
                formatter,
                "FormatterError::NumberSignString: Unable to retrieve the formatted string for the \
                NumberSign index {}.",
                index
            ),
            FormatterError::SelectorsIndex(index) => write!(
                formatter,
                "FormatterError::SelectorsIndex: The index {} is not found in the collected \
                selectors.",
                index
            ),
            FormatterError::SelectorsIndexNamed(identifier, index) => write!(
                formatter,
                "FormatterError::SelectorsIndexNamed: Failed to retrieve the string for the named \
                string ‘{}’ of the selectors index {}.",
                identifier, index
            ),
            FormatterError::PlaceholderValue(part, placeholder) => write!(
                formatter,
                "FormatterError::PlaceholderValue: The placeholder value was not found for the \
                pattern part ‘{}’ of the placeholder ‘{}’.",
                part, placeholder,
            ),
            FormatterError::InvalidValue(part) => write!(
                formatter,
                "FormatterError::InvalidValue: Invalid value type was provided for the pattern \
                part ‘{}’.",
                part
            ),
            FormatterError::NamedStringIdentifier(identifier) => write!(
                formatter,
                "FormatterError::NamedStringIdentifier: The named string identifier ‘{}’ already \
                exists. The identifiers must be unique and not ‘_’.",
                identifier
            ),
            FormatterError::NoIcuProvider => write!(
                formatter,
                "FormatterError::NoIcuProvider: Build error: At least one ICU4X data provider must \
                be specified for the crate ‘i18n_icu’ using the crate's features."
            ),
            FormatterError::NeverReached => write!(
                formatter,
                "FormatterError::NeverReached: Build error: Should never have reached this match \
                branch."
            ),
        }
    }
}

impl Error for FormatterError {}

impl From<LanguageTagRegistryError> for FormatterError {
    fn from(error: LanguageTagRegistryError) -> FormatterError {
        FormatterError::LanguageTagRegistry(error)
    }
}

impl From<LocaliserError> for FormatterError {
    fn from(error: LocaliserError) -> FormatterError {
        FormatterError::Localiser(Box::new(error))
    }
}

impl From<DataError> for FormatterError {
    fn from(error: DataError) -> FormatterError {
        FormatterError::Provider(error)
    }
}

impl From<IcuParserError> for FormatterError {
    fn from(error: IcuParserError) -> FormatterError {
        FormatterError::Locale(error)
    }
}

impl From<LimitError> for FormatterError {
    fn from(error: LimitError) -> FormatterError {
        FormatterError::Decimal(error)
    }
}

impl From<DateTimeError> for FormatterError {
    fn from(error: DateTimeError) -> FormatterError {
        FormatterError::DateTime(error)
    }
}

#[cfg(feature = "experimental")]
impl From<DurationFormatterOptionsError> for FormatterError {
    fn from(error: DurationFormatterOptionsError) -> FormatterError {
        FormatterError::Duration(error)
    }
}

impl From<CommandError> for FormatterError {
    fn from(error: CommandError) -> FormatterError {
        FormatterError::Command(error)
    }
}

impl From<TreeError> for FormatterError {
    fn from(error: TreeError) -> FormatterError {
        FormatterError::Tree(error)
    }
}
