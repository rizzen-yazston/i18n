// This file is part of `i18n_localiser-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_localiser-rizzen-yazston` crate.

//! Testing `Localiser`.

use i18n_core::{IcuDataProvider, LanguageTagRegistry, LocalisationData, PlaceholderValue};
use i18n_lexer::IcuData;
use i18n_localiser::{CommandRegistry, Localiser, LocaliserError, LocaliserPreferences};
use i18n_provider_sqlite3::LocalisationProviderSqlite3;
use std::collections::HashMap;

#[cfg(not(feature = "sync"))]
use std::rc::Rc as RefCount;

#[cfg(feature = "sync")]
#[cfg(target_has_atomic = "ptr")]
use std::sync::Arc as RefCount;

use std::error::Error;

#[test]
fn format_with_language() -> Result<(), Box<dyn Error>> {
    let icu_data_provider = RefCount::new(IcuDataProvider::Internal);
    let icu_data = RefCount::new(IcuData::try_new(icu_data_provider.as_ref())?);
    let language_tag_registry = RefCount::new(LanguageTagRegistry::default());
    let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
        "./l10n/",
        &language_tag_registry,
        false,
        false,
    )?);
    let command_registry = RefCount::new(CommandRegistry::new());
    let preferences = RefCount::new(LocaliserPreferences::default());
    let localiser = Localiser::try_new(
        &RefCount::new(localisation_provider),
        &icu_data_provider,
        &icu_data,
        &language_tag_registry,
        &command_registry,
        &preferences,
    )?;
    let mut values = HashMap::<String, PlaceholderValue>::new();
    values.insert(
        "collection".to_string(),
        PlaceholderValue::String("i18n_localiser".to_string()),
    );
    values.insert(
        "identifier".to_string(),
        PlaceholderValue::String("string_not_found".to_string()),
    );
    values.insert(
        "language_tag".to_string(),
        PlaceholderValue::String("en-ZA".to_string()),
    );
    values.insert(
        "fallback".to_string(),
        PlaceholderValue::String("true".to_string()),
    );
    let lstring = localiser.format_with_language(
        "i18n_localiser",
        "string_not_found",
        &values,
        &language_tag_registry.normalise("en-ZA").unwrap(),
        None,
        None,
    )?;
    assert_eq!(
        lstring.0.as_str(),
        "No string was found for the collection ‘i18n_localiser’ with identifier \
        ‘string_not_found’ for the language tag ‘en-ZA’. Fallback was used: True.",
        "Check placeholder values."
    );
    Ok(())
}

#[test]
fn format() -> Result<(), Box<dyn Error>> {
    let icu_data_provider = RefCount::new(IcuDataProvider::Internal);
    let icu_data = RefCount::new(IcuData::try_new(icu_data_provider.as_ref())?);
    let language_tag_registry = RefCount::new(LanguageTagRegistry::default());
    let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
        "./l10n/",
        &language_tag_registry,
        false,
        false,
    )?);
    let command_registry = RefCount::new(CommandRegistry::new());
    let preferences = RefCount::new(LocaliserPreferences::default());
    let localiser = Localiser::try_new(
        &RefCount::new(localisation_provider),
        &icu_data_provider,
        &icu_data,
        &language_tag_registry,
        &command_registry,
        &preferences,
    )?;
    let mut values = HashMap::<String, PlaceholderValue>::new();
    values.insert(
        "collection".to_string(),
        PlaceholderValue::String("i18n_localiser".to_string()),
    );
    values.insert(
        "identifier".to_string(),
        PlaceholderValue::String("cache_entry".to_string()),
    );
    let lstring = localiser.format("i18n_localiser", "cache_entry", &values)?;
    assert_eq!(
        lstring.0.as_str(),
        "Unable to get the string for the collection ‘i18n_localiser’ with the identifier \
        ‘cache_entry’ as the cache entry requires values for formatting.",
        "Check placeholder values."
    );
    Ok(())
}

#[test]
fn literal_with_language() -> Result<(), Box<dyn Error>> {
    let icu_data_provider = RefCount::new(IcuDataProvider::Internal);
    let icu_data = RefCount::new(IcuData::try_new(icu_data_provider.as_ref())?);
    let language_tag_registry = RefCount::new(LanguageTagRegistry::default());
    let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
        "./l10n/",
        &language_tag_registry,
        false,
        false,
    )?);
    let command_registry = RefCount::new(CommandRegistry::new());
    let preferences = RefCount::new(LocaliserPreferences::default());
    let localiser = Localiser::try_new(
        &RefCount::new(localisation_provider),
        &icu_data_provider,
        &icu_data,
        &language_tag_registry,
        &command_registry,
        &preferences,
    )?;
    let lstring = localiser.literal_with_language(
        "i18n_localiser",
        "cache_entry",
        &language_tag_registry.normalise("en-ZA").unwrap(),
        None,
        None,
    )?;
    assert_eq!(
        lstring.0.as_str(),
        "Unable to get the string for the collection ‘{collection}’ with the identifier \
        ‘{identifier}’ as the cache entry requires values for formatting.",
        "Check placeholder values."
    );
    Ok(())
}

#[test]
fn literal() -> Result<(), Box<dyn Error>> {
    let icu_data_provider = RefCount::new(IcuDataProvider::Internal);
    let icu_data = RefCount::new(IcuData::try_new(icu_data_provider.as_ref())?);
    let language_tag_registry = RefCount::new(LanguageTagRegistry::default());
    let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
        "./l10n/",
        &language_tag_registry,
        false,
        false,
    )?);
    let command_registry = RefCount::new(CommandRegistry::new());
    let preferences = RefCount::new(LocaliserPreferences::default());
    let localiser = Localiser::try_new(
        &RefCount::new(localisation_provider),
        &icu_data_provider,
        &icu_data,
        &language_tag_registry,
        &command_registry,
        &preferences,
    )?;
    let lstring = localiser.literal("i18n_localiser", "cache_entry")?;
    assert_eq!(
        lstring.0.as_str(),
        "Unable to get the string for the collection ‘{collection}’ with the identifier \
        ‘{identifier}’ as the cache entry requires values for formatting.",
        "Check placeholder values."
    );
    Ok(())
}

#[test]
fn format_localisation_data_with_language() -> Result<(), Box<dyn Error>> {
    let icu_data_provider = RefCount::new(IcuDataProvider::Internal);
    let icu_data = RefCount::new(IcuData::try_new(icu_data_provider.as_ref())?);
    let language_tag_registry = RefCount::new(LanguageTagRegistry::default());
    let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
        "./l10n/",
        &language_tag_registry,
        false,
        false,
    )?);
    let command_registry = RefCount::new(CommandRegistry::new());
    let preferences = RefCount::new(LocaliserPreferences::default());
    let localiser = Localiser::try_new(
        &RefCount::new(localisation_provider),
        &icu_data_provider,
        &icu_data,
        &language_tag_registry,
        &command_registry,
        &preferences,
    )?;
    let language = language_tag_registry.normalise("en-ZA").unwrap();
    let mut values = HashMap::<String, PlaceholderValue>::new();
    values.insert(
        "collection".to_string(),
        PlaceholderValue::String("i18n_localiser".to_string()),
    );
    values.insert(
        "identifier".to_string(),
        PlaceholderValue::String("string_not_found".to_string()),
    );
    values.insert(
        "language_tag".to_string(),
        PlaceholderValue::String("en-ZA".to_string()),
    );
    values.insert(
        "fallback".to_string(),
        PlaceholderValue::String("true".to_string()),
    );
    let data = LocalisationData {
        collection: "i18n_localiser".to_string(),
        identifier: "string_not_found".to_string(),
        values: Some(values),
    };
    let lstring = localiser.format_localisation_data_with_language(&data, &language, None, None)?;
    assert_eq!(
        lstring.0.as_str(),
        "No string was found for the collection ‘i18n_localiser’ with identifier \
        ‘string_not_found’ for the language tag ‘en-ZA’. Fallback was used: True.",
        "Check placeholder values."
    );
    Ok(())
}

#[test]
fn format_localisation_data() -> Result<(), Box<dyn Error>> {
    let icu_data_provider = RefCount::new(IcuDataProvider::Internal);
    let icu_data = RefCount::new(IcuData::try_new(icu_data_provider.as_ref())?);
    let language_tag_registry = RefCount::new(LanguageTagRegistry::default());
    let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
        "./l10n/",
        &language_tag_registry,
        false,
        false,
    )?);
    let command_registry = RefCount::new(CommandRegistry::new());
    let preferences = RefCount::new(LocaliserPreferences::default());
    let localiser = Localiser::try_new(
        &RefCount::new(localisation_provider),
        &icu_data_provider,
        &icu_data,
        &language_tag_registry,
        &command_registry,
        &preferences,
    )?;
    let mut values = HashMap::<String, PlaceholderValue>::new();
    values.insert(
        "collection".to_string(),
        PlaceholderValue::String("i18n_localiser".to_string()),
    );
    values.insert(
        "identifier".to_string(),
        PlaceholderValue::String("string_not_found".to_string()),
    );
    values.insert(
        "language_tag".to_string(),
        PlaceholderValue::String("en-ZA".to_string()),
    );
    values.insert(
        "fallback".to_string(),
        PlaceholderValue::String("true".to_string()),
    );
    let data = LocalisationData {
        collection: "i18n_localiser".to_string(),
        identifier: "string_not_found".to_string(),
        values: Some(values),
    };
    let lstring = localiser.format_localisation_data(&data)?;
    assert_eq!(
        lstring.0.as_str(),
        "No string was found for the collection ‘i18n_localiser’ with identifier \
        ‘string_not_found’ for the language tag ‘en-ZA’. Fallback was used: True.",
        "Check placeholder values."
    );
    Ok(())
}

#[test]
fn format_error_with_language() -> Result<(), Box<dyn Error>> {
    let icu_data_provider = RefCount::new(IcuDataProvider::Internal);
    let icu_data = RefCount::new(IcuData::try_new(icu_data_provider.as_ref())?);
    let language_tag_registry = RefCount::new(LanguageTagRegistry::default());
    let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
        "./l10n/",
        &language_tag_registry,
        false,
        false,
    )?);
    let command_registry = RefCount::new(CommandRegistry::new());
    let preferences = RefCount::new(LocaliserPreferences::default());
    let localiser = Localiser::try_new(
        &RefCount::new(localisation_provider),
        &icu_data_provider,
        &icu_data,
        &language_tag_registry,
        &command_registry,
        &preferences,
    )?;
    let language = language_tag_registry.normalise("en-ZA").unwrap();
    let error = LocaliserError::StringNotFound(
        "application".to_string(),
        "not_exists".to_string(),
        language.as_str().to_string(),
        false,
    );
    let lstring = localiser
        .format_error_with_language(&error, &language, None, None)
        .unwrap();
    assert_eq!(
        lstring.0.as_str(),
        "LocaliserError::StringNotFound: ‘No string was found for the collection ‘application’ \
        with identifier ‘not_exists’ for the language tag ‘en-ZA’. Fallback was used: False.’.",
        "Check placeholder values."
    );
    Ok(())
}

#[test]
fn format_error() -> Result<(), Box<dyn Error>> {
    let icu_data_provider = RefCount::new(IcuDataProvider::Internal);
    let icu_data = RefCount::new(IcuData::try_new(icu_data_provider.as_ref())?);
    let language_tag_registry = RefCount::new(LanguageTagRegistry::default());
    let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
        "./l10n/",
        &language_tag_registry,
        false,
        false,
    )?);
    let command_registry = RefCount::new(CommandRegistry::new());
    let preferences = RefCount::new(LocaliserPreferences::default());
    let localiser = Localiser::try_new(
        &RefCount::new(localisation_provider),
        &icu_data_provider,
        &icu_data,
        &language_tag_registry,
        &command_registry,
        &preferences,
    )?;
    let language = language_tag_registry.normalise("en-ZA").unwrap();
    let error = LocaliserError::StringNotFound(
        "application".to_string(),
        "not_exists".to_string(),
        language.as_str().to_string(),
        false,
    );
    let lstring = localiser.format_error(&error).unwrap();
    assert_eq!(
        lstring.0.as_str(),
        "LocaliserError::StringNotFound: ‘No string was found for the collection ‘application’ \
        with identifier ‘not_exists’ for the language tag ‘en-ZA’. Fallback was used: False.’.",
        "Check placeholder values."
    );
    Ok(())
}
