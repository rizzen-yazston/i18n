// This file is part of `i18n_provider-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_provider-rizzen-yazston` crate.

use core::fmt::{Display, Formatter, Result};
use i18n_utility::{
    LocalisationData, LocalisationErrorTrait, LocalisationTrait, PlaceholderValue, RegistryError,
};
use std::{
    collections::HashMap,
    error::Error, // Experimental in `core` crate.
};

#[cfg(not(feature = "sync"))]
use std::rc::Rc as RefCount;

#[cfg(feature = "sync")]
#[cfg(target_has_atomic = "ptr")]
use std::sync::Arc as RefCount;

pub trait ProviderErrorTrait: LocalisationTrait + Error + Display {}

/// Contains the possible errors that may occur within the provider.
///
/// The `ProviderError` type consists of the follow:
///
/// * `CollectionNotFound`: Indicates requested collection is not found,
///
/// * `LanguageTagRegistry`: Wraps the language tag registry [`RegistryError`],
///
/// * `DefaultLanguage`: Expected default language was not found,
///
/// * `InvalidDefaultLanguage`: Default language is not in collection's language
///     list,
///
/// * `DefaultLanguageCount`: No strings for collection's default language,
///
/// * `Custom`: Holds provider specific errors such as IO, Sqlite, etc.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ProviderError {
    CollectionNotFound(String), // collection
    LanguageTagRegistry(RegistryError),
    DefaultLanguage(String),              // collection
    InvalidDefaultLanguage(String),       // collection
    DefaultLanguageCount(String, String), // collection, language
    Custom(RefCount<Box<dyn ProviderErrorTrait>>),
}

impl LocalisationErrorTrait for ProviderError {}

impl LocalisationTrait for ProviderError {
    fn localisation_data(&self) -> LocalisationData {
        let type_string = PlaceholderValue::String("ProviderError".to_string());
        match self {
            ProviderError::CollectionNotFound(ref collection) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "collection".to_string(),
                    PlaceholderValue::String(collection.clone()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider".to_string(),
                    identifier: "collection_not_found".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("CollectionNotFound".to_string()),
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
            ProviderError::LanguageTagRegistry(ref error) => {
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
            ProviderError::DefaultLanguage(ref collection) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "collection".to_string(),
                    PlaceholderValue::String(collection.clone()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider".to_string(),
                    identifier: "default_language".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("DefaultLanguage".to_string()),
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
            ProviderError::InvalidDefaultLanguage(ref collection) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "collection".to_string(),
                    PlaceholderValue::String(collection.clone()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider".to_string(),
                    identifier: "invalid_default_language".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("InvalidDefaultLanguage".to_string()),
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
            ProviderError::DefaultLanguageCount(ref collection, ref language) => {
                let mut message_values = HashMap::<String, PlaceholderValue>::new();
                message_values.insert(
                    "collection".to_string(),
                    PlaceholderValue::String(collection.clone()),
                );
                message_values.insert(
                    "language".to_string(),
                    PlaceholderValue::String(language.clone()),
                );
                let message = LocalisationData {
                    collection: "i18n_provider".to_string(),
                    identifier: "default_language_count".to_string(),
                    values: Some(message_values),
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("DefaultLanguageCount".to_string()),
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
            ProviderError::Custom(ref error) => {
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Custom".to_string()),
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
        }
    }
}

impl Display for ProviderError {
    fn fmt(&self, formatter: &mut Formatter) -> Result {
        match self {
            ProviderError::CollectionNotFound( ref collection ) => write!(
                formatter, "ProviderError::CollectionNotFound: The collection ‘{}’ could not found.", collection
            ),
            ProviderError::LanguageTagRegistry( ref error ) => write!(
                formatter, "ProviderError::LanguageTagRegistry: [{}].", error
            ),
            ProviderError::DefaultLanguage( ref collection ) => write!(
                formatter,
                "ProviderError::DefaultLanguage: The default language tag is missing for the collection ‘{}’.",
                collection
            ),
            ProviderError::InvalidDefaultLanguage( ref collection ) => write!(
                formatter,
                "ProviderError::InvalidDefaultLanguage: The default language tag is invalid for the collection ‘{}’.",
                collection
            ),
            ProviderError::DefaultLanguageCount( ref collection, ref language ) => write!(
                formatter,
                "ProviderError::DefaultLanguageCount: There are no localisation strings in the collection ‘{}’ for the \
                default language tag ‘{}’.",
                collection,
                language
            ),
            ProviderError::Custom( ref error ) => write!(
                formatter, "ProviderError::Custom: [{}].", error
            ),
        }
    }
}

impl Error for ProviderError {}

impl From<RegistryError> for ProviderError {
    fn from(error: RegistryError) -> ProviderError {
        ProviderError::LanguageTagRegistry(error)
    }
}
