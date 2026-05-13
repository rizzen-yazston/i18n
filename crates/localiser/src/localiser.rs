// This file is part of `i18n_localiser-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_localiser-rizzen-yazston` crate.

use crate::{
    CommandRegistry, DataProvider, Formatter, FormatterConstants, FormatterError,
    FormatterPreferences, LocaliserError,
};
use i18n_lexer::IcuDataProvider;
use i18n_provider::LocalisationProviderTrait;
use i18n_utility::{
    LanguageTag, LanguageTagRegistry, LocalisationData, LocalisationErrorTrait, PlaceholderValue,
    ScriptData,
};
use icu_locale::{LocaleExpander, TransformResult};
use std::{
    collections::HashMap,
    time::{SystemTime, UNIX_EPOCH},
};

#[cfg(not(feature = "icu_extended"))]
use icu_locale::LanguageIdentifier;

#[cfg(feature = "icu_extended")]
use icu_locale::Locale;

#[cfg(not(feature = "sync"))]
use std::cell::RefCell as MutCell;

#[cfg(not(feature = "sync"))]
use std::rc::Rc as RefCount;

#[cfg(feature = "sync")]
#[cfg(target_has_atomic = "ptr")]
use std::sync::{Arc as RefCount, RwLock as MutCell};

#[cfg(feature = "log")]
use log::debug;

#[cfg(doc)]
use std::sync::Arc;

#[cfg(doc)]
use std::rc::Rc;

/// A localiser that connects to a localisation string data store to obtain
/// strings for the specified language using a string identifier, and formatting
/// the string to replace any placeholders within the string with the provided
/// values.
///
/// The localiser can cache retrieved strings after parsing the string for
/// placeholder replacement.
///
/// The localiser uses all the other component crates that make up the `i18n`
/// project. Ideally, one only needs to use the meta crate `i18n`, as it
/// includes all the crates, including this `i18n_localiser` crate.
#[derive(Clone)]
pub struct Localiser {
    localisation_provider: RefCount<Box<dyn LocalisationProviderTrait>>,
    icu_data_provider: RefCount<IcuDataProvider>,
    language_registry: RefCount<LanguageTagRegistry>,
    command_registry: RefCount<CommandRegistry>,
    grammar: String,
    cache: MutCell<HashMap<String, (CacheData, u64)>>,
    formatter_constants: RefCount<FormatterConstants>,
    formatter_preferences: RefCount<FormatterPreferences>,
    language_tag: RefCount<LanguageTag>,
    language_script_data: Option<ScriptData>,
    fallback: bool,
    message_caching: Option<u64>,
}

impl Localiser {
    /// Create a new `Localiser` instance using the provided parameter:
    /// localisation_provider `&Rc<Box<dyn LocalisationProviderTrait>>`,
    /// icu_data_provider `&Rc<IcuDataProvider>`,
    /// language_tag_registry `&Rc<LanguageTagRegistry>`,
    /// command_registry `&Rc<CommandRegistry>`,
    /// script_data_provider `&Rc<DataProvider>`,
    /// locale_expander `&Rc<LocaleExpander>` and
    /// preferences `&Rc<LocaliserPreferences>`.
    ///
    /// If using the `i18n` crate feature `sync`, the `&Rc<...>` is changed to
    /// `&Arc<...>`.
    ///
    /// # Examples
    ///
    /// ```
    /// // use i18n_lexer::{IcuDataProvider, DataProvider};
    /// use i18n_lexer::IcuDataProvider;
    /// use i18n_utility::{LanguageTagRegistry, PlaceholderValue};
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_localiser::{
    ///     CommandRegistry, Localiser, LocaliserPreferences, script::DataProvider,
    /// };
    /// use icu_locale::LocaleExpander;
    /// use std::collections::HashMap;
    /// use std::rc::Rc;
    /// use std::error::Error;
    ///
    /// fn message() -> Result<(), Box<dyn Error>> {
    ///     //let icu_data_provider = Rc::new( IcuDataProvider::try_new( DataProvider::Internal )? );
    ///     let icu_data_provider = Rc::new(IcuDataProvider::Internal);
    ///     let language_tag_registry = Rc::new(LanguageTagRegistry::default());
    ///     let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
    ///         "./l10n/",
    ///         &language_tag_registry,
    ///         false,
    ///     )?);
    ///     //let localisation_provider = LocalisationProviderSqlite3::try_new(
    ///     //    "./l10n/", &language_tag_registry, false
    ///     //)?;
    ///     let command_registry = Rc::new(CommandRegistry::new());
    ///     let script_data_provider = Rc::new(DataProvider::new());
    ///     let locale_expander = Rc::new(LocaleExpander::new_extended());
    ///     let preferences = Rc::new(LocaliserPreferences::default());
    ///     let mut localiser = Localiser::try_new(
    ///         &Rc::new(localisation_provider),
    ///         &icu_data_provider,
    ///         &language_tag_registry,
    ///         //Box::new(localisation_provider),
    ///         &command_registry,
    ///         &script_data_provider,
    ///         &locale_expander,
    ///         &preferences,
    ///         /*
    ///         true,
    ///         true,
    ///         "en-ZA",
    ///         */
    ///     )?;
    ///     /*
    ///     let mut localiser = Localiser::try_new(
    ///         &icu_data_provider, &language_tag_registry, Box::new( localisation_provider ),
    ///         &command_registry, true, true, "en-ZA",
    ///     )?;
    ///     let tag = language_tag_registry.tag("en-ZA").expect("Failed to normalise language tag.");
    ///     */
    ///     let mut values = HashMap::<String, PlaceholderValue>::new();
    ///     values.insert(
    ///         "collection".to_string(),
    ///         PlaceholderValue::String( "i18n_localiser".to_string() )
    ///     );
    ///     values.insert(
    ///         "identifier".to_string(),
    ///         PlaceholderValue::String( "string_not_found".to_string() )
    ///     );
    ///     values.insert(
    ///         "language_tag".to_string(),
    ///         PlaceholderValue::String( "en-ZA".to_string() )
    ///     );
    ///     values.insert(
    ///         "fallback".to_string(),
    ///         PlaceholderValue::String( "true".to_string() )
    ///     );
    ///     let lstring = localiser.format(
    ///         "i18n_localiser",
    ///         "string_not_found",
    ///         &values,
    ///         /*
    ///         &tag,
    ///         None,
    ///         None
    ///         */
    ///     )?;
    ///     assert_eq!(
    ///         lstring.0.as_str(),
    ///         "No string was found for the collection ‘i18n_localiser’ with identifier ‘string_not_found’ and the \
    ///             language tag ‘en-ZA’. Fallback was used: True.",
    ///         "Check placeholder values."
    ///     );
    ///     Ok( () )
    /// }
    /// ```
    ///
    /// [`Rc`]: std::rc::Rc
    /// [`Arc`]: std::sync::Arc
    pub fn try_new(
        localisation_provider: &RefCount<Box<dyn LocalisationProviderTrait>>,
        icu_data_provider: &RefCount<IcuDataProvider>,
        language_tag_registry: &RefCount<LanguageTagRegistry>,
        command_registry: &RefCount<CommandRegistry>,
        script_data_provider: &RefCount<DataProvider>,
        locale_expander: &RefCount<LocaleExpander>,
        preferences: &RefCount<LocaliserPreferences>,
    ) -> Result<Localiser, LocaliserError> {
        let formatter_constants = if let Some(constants) = preferences.formatter_constants.as_ref()
        {
            RefCount::clone(constants)
        } else {
            RefCount::new(FormatterConstants::new())
        };
        let formatter_preferences =
            if let Some(formatter) = preferences.formatter_preferences.as_ref() {
                RefCount::clone(formatter)
            } else {
                RefCount::new(FormatterPreferences::default())
            };
        let language_tag = if let Some(tag) = preferences.language_tag.as_ref() {
            RefCount::clone(tag)
        } else {
            localisation_provider.repository_language()?
        };
        let fallback = preferences.fallback.unwrap_or(true);
        let message_caching = preferences.caching;
        let language_script_data =
            script_data_for_language_tag(&language_tag, script_data_provider, locale_expander);
        Ok(Localiser {
            localisation_provider: RefCount::clone(localisation_provider),
            icu_data_provider: RefCount::clone(icu_data_provider),
            language_registry: RefCount::clone(language_tag_registry),
            command_registry: RefCount::clone(command_registry),
            grammar: "{}`#".to_string(),
            cache: MutCell::new(HashMap::<String, (CacheData, u64)>::new()),
            formatter_constants,
            formatter_preferences,
            language_tag,
            language_script_data,
            fallback,
            message_caching,
        })
    }

    /// Obtain the default language for the `Localiser` instance.
    pub fn default_language(&self) -> &RefCount<LanguageTag> {
        &self.language_tag
    }

    /// Obtain the localisation provider for the `Localiser` instance.
    #[allow(clippy::borrowed_box)]
    pub fn localisation_provider(&self) -> &RefCount<Box<dyn LocalisationProviderTrait>> {
        &self.localisation_provider
    }

    /// Obtain the language tag registry for the `Localiser` instance.
    pub fn language_tag_registry(&self) -> &RefCount<LanguageTagRegistry> {
        &self.language_registry
    }

    /// Obtain the command registry for the `Localiser` instance.
    pub fn command_registry(&self) -> &RefCount<CommandRegistry> {
        &self.command_registry
    }

    /// Obtain the ICU data provider for the `Localiser` instance.
    pub fn icu_data_provider(&self) -> &RefCount<IcuDataProvider> {
        &self.icu_data_provider
    }

    /// Obtain the grammar syntax characters that is used by the localiser.
    pub fn grammar(&self) -> &str {
        self.grammar.as_str()
    }

    /// Obtain the formatter constants that is used by the localiser.
    pub fn formatter_constants(&self) -> &RefCount<FormatterConstants> {
        &self.formatter_constants
    }

    /// Obtain the formatter preferences that is used by the localiser.
    pub fn formatter_preferences(&self) -> &RefCount<FormatterPreferences> {
        &self.formatter_preferences
    }

    /// Obtain the whether fallback is used by the localiser.
    pub fn fallback(&self) -> bool {
        self.fallback
    }

    /// Obtain the whether caching is used by the localiser.
    pub fn caching(&self) -> &Option<u64> {
        &self.message_caching
    }

    /// For the specified message collection and identifier, format the message
    /// using the placeholder values and the specified language. Optionally passing
    /// `Some(bool)` specifies whether to fallback (`true`) to the default language
    /// tag of string identifier when there is no string pattern for the specified
    /// language. Optionally passing `Some(bool)` specifies whether the localiser
    /// should cache for reuse (`true`). Passing of `None` for either parameter
    /// indicates to use the `Localiser` instance preferences.
    ///
    /// # Examples
    ///
    /// ```
    /// // use i18n_lexer::{IcuDataProvider, DataProvider};
    /// use i18n_lexer::IcuDataProvider;
    /// use i18n_utility::{LanguageTagRegistry, PlaceholderValue};
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_localiser::{
    ///     CommandRegistry, Localiser, LocaliserPreferences, script::DataProvider,
    /// };
    /// use icu_locale::LocaleExpander;
    /// use std::collections::HashMap;
    /// use std::rc::Rc;
    /// use std::error::Error;
    ///
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     //let icu_data_provider = Rc::new( IcuDataProvider::try_new( DataProvider::Internal )? );
    ///     let icu_data_provider = Rc::new(IcuDataProvider::Internal);
    ///     let language_tag_registry = Rc::new(LanguageTagRegistry::default());
    ///     let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
    ///         "./l10n/",
    ///         &language_tag_registry,
    ///         false,
    ///     )?);
    ///     //let localisation_provider = LocalisationProviderSqlite3::try_new(
    ///     //    "./l10n/", &language_tag_registry, false
    ///     //)?;
    ///     let command_registry = Rc::new(CommandRegistry::new());
    ///     let script_data_provider = Rc::new(DataProvider::new());
    ///     let locale_expander = Rc::new(LocaleExpander::new_extended());
    ///     let preferences = Rc::new(LocaliserPreferences::default());
    ///     let mut localiser = Localiser::try_new(
    ///         &Rc::new(localisation_provider),
    ///         &icu_data_provider,
    ///         &language_tag_registry,
    ///         //Box::new(localisation_provider),
    ///         &command_registry,
    ///         &script_data_provider,
    ///         &locale_expander,
    ///         &preferences,
    ///         /*
    ///         true,
    ///         true,
    ///         "en-ZA",
    ///         */
    ///     )?;
    ///     /*
    ///     let mut localiser = Localiser::try_new(
    ///         &icu_data_provider, &language_tag_registry, Box::new( localisation_provider ),
    ///         &command_registry, true, true, "en-ZA",
    ///     )?;
    ///     */
    ///     let tag = language_tag_registry.tag("en-ZA").expect("Failed to normalise language tag.");
    ///     let mut values = HashMap::<String, PlaceholderValue>::new();
    ///     values.insert(
    ///         "collection".to_string(),
    ///         PlaceholderValue::String( "i18n_localiser".to_string() )
    ///     );
    ///     values.insert(
    ///         "identifier".to_string(),
    ///         PlaceholderValue::String( "string_not_found".to_string() )
    ///     );
    ///     values.insert(
    ///         "language_tag".to_string(),
    ///         PlaceholderValue::String( "en-ZA".to_string() )
    ///     );
    ///     values.insert(
    ///         "fallback".to_string(),
    ///         PlaceholderValue::String( "true".to_string() )
    ///     );
    ///     let lstring = localiser.format_with_language(
    ///         "i18n_localiser",
    ///         "string_not_found",
    ///         &values,
    ///         &tag,
    ///         None,
    ///         None
    ///     )?;
    ///     assert_eq!(
    ///         lstring.0.as_str(),
    ///         "No string was found for the collection ‘i18n_localiser’ with identifier ‘string_not_found’ for the \
    ///             language tag ‘en-ZA’. Fallback was used: True.",
    ///         "Check placeholder values."
    ///     );
    ///     Ok( () )
    /// }
    /// ```
    pub fn format_with_language(
        &self,
        collection: &str,
        identifier: &str,
        values: &HashMap<String, PlaceholderValue>,
        language_tag: &RefCount<LanguageTag>,
        // true = fallback to default language, None = use the Localiser preference.
        fallback: Option<bool>,
        // true = cache the resultant Formatter for repeating use with different values.
        caching: Option<bool>,
    ) -> Result<(RefCount<String>, RefCount<LanguageTag>), LocaliserError> {
        #[cfg(feature = "log")]
        debug!("Localiser is using format().");

        let bool_fallback = fallback.unwrap_or(self.fallback);
        let bool_caching = caching.unwrap_or(self.message_caching.is_some());
        self.actual_format(
            collection,
            identifier,
            values,
            language_tag,
            bool_fallback,
            bool_caching,
        )
    }

    /// For the specified message collection and identifier, format the message
    /// using the values for the placeholders and the `Localiser` instance
    /// preferences.
    ///
    /// # Examples
    ///
    /// ```
    /// // use i18n_lexer::{IcuDataProvider, DataProvider};
    /// use i18n_lexer::IcuDataProvider;
    /// use i18n_utility::{LanguageTagRegistry, PlaceholderValue};
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_localiser::{
    ///     CommandRegistry, Localiser, LocaliserPreferences, script::DataProvider,
    /// };
    /// use icu_locale::LocaleExpander;
    /// use std::collections::HashMap;
    /// use std::rc::Rc;
    /// use std::error::Error;
    ///
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     //let icu_data_provider = Rc::new( IcuDataProvider::try_new( DataProvider::Internal )? );
    ///     let icu_data_provider = Rc::new(IcuDataProvider::Internal);
    ///     let language_tag_registry = Rc::new(LanguageTagRegistry::default());
    ///     let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
    ///         "./l10n/",
    ///         &language_tag_registry,
    ///         false,
    ///     )?);
    ///     //let localisation_provider = LocalisationProviderSqlite3::try_new(
    ///     //    "./l10n/", &language_tag_registry, false
    ///     //)?;
    ///     let command_registry = Rc::new(CommandRegistry::new());
    ///     let script_data_provider = Rc::new(DataProvider::new());
    ///     let locale_expander = Rc::new(LocaleExpander::new_extended());
    ///     let preferences = Rc::new(LocaliserPreferences::default());
    ///     let mut localiser = Localiser::try_new(
    ///         &Rc::new(localisation_provider),
    ///         &icu_data_provider,
    ///         &language_tag_registry,
    ///         //Box::new(localisation_provider),
    ///         &command_registry,
    ///         &script_data_provider,
    ///         &locale_expander,
    ///         &preferences,
    ///         /*
    ///         true,
    ///         true,
    ///         "en-ZA",
    ///         */
    ///     )?;
    ///     /*
    ///     let mut localiser = Localiser::try_new(
    ///         &icu_data_provider, &language_tag_registry, Box::new( localisation_provider ),
    ///         &command_registry, true, true, "en-ZA",
    ///     )?;
    ///     let tag = language_tag_registry.tag("en-ZA").expect("Failed to normalise language tag.");
    ///     */
    ///     let mut values = HashMap::<String, PlaceholderValue>::new();
    ///     values.insert(
    ///         "collection".to_string(),
    ///         PlaceholderValue::String( "i18n_localiser".to_string() )
    ///     );
    ///     values.insert(
    ///         "identifier".to_string(),
    ///         PlaceholderValue::String( "cache_entry".to_string() )
    ///     );
    ///     let lstring = localiser.format/*_with_defaults*/(
    ///         "i18n_localiser",
    ///         "cache_entry",
    ///         &values,
    ///     )?;
    ///     assert_eq!(
    ///         lstring.0.as_str(),
    ///         "Unable to get the string for the collection ‘i18n_localiser’ with the identifier ‘cache_entry’ as the \
    ///         cache entry requires values for formatting.",
    ///         "Check placeholder values."
    ///     );
    ///     Ok( () )
    /// }
    /// ```
    pub fn format(
        &self,
        collection: &str,
        identifier: &str,
        values: &HashMap<String, PlaceholderValue>,
    ) -> Result<(RefCount<String>, RefCount<LanguageTag>), LocaliserError> {
        #[cfg(feature = "log")]
        debug!("Localiser is using format_with_defaults().");

        self.actual_format(
            collection,
            identifier,
            values,
            &self.language_tag,
            self.fallback,
            self.message_caching.is_some(),
        )
    }

    /// For the specified message collection and identifier, obtain the literal
    /// string for the specified language. Optionally passing `Some(bool)`
    /// specifies whether to fallback (`true`) to the default language tag of
    /// string identifier when there is no string pattern for the specified
    /// language. Optionally passing `Some(bool)` specifies whether the localiser
    /// should cache for reuse (`true`). Passing of `None` for either parameter
    /// indicates to use the `Localiser` instance preferences.
    ///
    /// # Examples
    ///
    /// ```
    /// // use i18n_lexer::{IcuDataProvider, DataProvider};
    /// use i18n_lexer::IcuDataProvider;
    /// use i18n_utility::{LanguageTagRegistry, PlaceholderValue};
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_localiser::{
    ///     CommandRegistry, Localiser, LocaliserPreferences, script::DataProvider,
    /// };
    /// use icu_locale::LocaleExpander;
    /// use std::collections::HashMap;
    /// use std::rc::Rc;
    /// use std::error::Error;
    ///
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     //let icu_data_provider = Rc::new( IcuDataProvider::try_new( DataProvider::Internal )? );
    ///     let icu_data_provider = Rc::new(IcuDataProvider::Internal);
    ///     let language_tag_registry = Rc::new(LanguageTagRegistry::default());
    ///     let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
    ///         "./l10n/",
    ///         &language_tag_registry,
    ///         false,
    ///     )?);
    ///     //let localisation_provider = LocalisationProviderSqlite3::try_new(
    ///     //    "./l10n/", &language_tag_registry, false
    ///     //)?;
    ///     let command_registry = Rc::new(CommandRegistry::new());
    ///     let script_data_provider = Rc::new(DataProvider::new());
    ///     let locale_expander = Rc::new(LocaleExpander::new_extended());
    ///     let preferences = Rc::new(LocaliserPreferences::default());
    ///     let mut localiser = Localiser::try_new(
    ///         &Rc::new(localisation_provider),
    ///         &icu_data_provider,
    ///         &language_tag_registry,
    ///         //Box::new(localisation_provider),
    ///         &command_registry,
    ///         &script_data_provider,
    ///         &locale_expander,
    ///         &preferences,
    ///         /*
    ///         true,
    ///         true,
    ///         "en-ZA",
    ///         */
    ///     )?;
    ///     /*
    ///     let mut localiser = Localiser::try_new(
    ///         &icu_data_provider, &language_tag_registry, Box::new( localisation_provider ),
    ///         &command_registry, true, true, "en-ZA",
    ///     )?;
    ///     */
    ///     let tag = language_tag_registry.tag("en-ZA").expect("Failed to normalise language tag.");
    ///     let lstring = localiser.literal_with_language(
    ///         "i18n_localiser",
    ///         "cache_entry",
    ///         &tag,
    ///         None,
    ///         None
    ///     )?;
    ///     assert_eq!(
    ///         lstring.0.as_str(),
    ///         "Unable to get the string for the collection ‘{collection}’ with the identifier ‘{identifier}’ as the \
    ///         cache entry requires values for formatting.",
    ///         "Check placeholder values."
    ///     );
    ///     Ok( () )
    /// }
    /// ```
    pub fn literal_with_language(
        &self,
        collection: &str,
        identifier: &str,
        language_tag: &RefCount<LanguageTag>,
        // true = fallback to default language, None = use the Localiser preference.
        fallback: Option<bool>,
        // true = cache the resultant Formatter for repeating use with different values.
        caching: Option<bool>,
    ) -> Result<(RefCount<String>, RefCount<LanguageTag>), LocaliserError> {
        #[cfg(feature = "log")]
        debug!("Localiser is using literal().");

        let bool_fallback = fallback.unwrap_or(self.fallback);
        let bool_caching = caching.unwrap_or(self.message_caching.is_some());
        self.actual_literal(
            collection,
            identifier,
            language_tag,
            bool_fallback,
            bool_caching,
        )
    }

    /// For the specified message collection and identifier, obtain the literal
    /// string using the `Localiser` instance preferences.
    ///
    /// # Examples
    ///
    /// ```
    /// // use i18n_lexer::{IcuDataProvider, DataProvider};
    /// use i18n_lexer::IcuDataProvider;
    /// use i18n_utility::{LanguageTagRegistry, PlaceholderValue};
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_localiser::{
    ///     CommandRegistry, Localiser, LocaliserPreferences, script::DataProvider,
    /// };
    /// use icu_locale::LocaleExpander;
    /// use std::collections::HashMap;
    /// use std::rc::Rc;
    /// use std::error::Error;
    ///
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     //let icu_data_provider = Rc::new( IcuDataProvider::try_new( DataProvider::Internal )? );
    ///     let icu_data_provider = Rc::new(IcuDataProvider::Internal);
    ///     let language_tag_registry = Rc::new(LanguageTagRegistry::default());
    ///     let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
    ///         "./l10n/",
    ///         &language_tag_registry,
    ///         false,
    ///     )?);
    ///     //let localisation_provider = LocalisationProviderSqlite3::try_new(
    ///     //    "./l10n/", &language_tag_registry, false
    ///     //)?;
    ///     let command_registry = Rc::new(CommandRegistry::new());
    ///     let script_data_provider = Rc::new(DataProvider::new());
    ///     let locale_expander = Rc::new(LocaleExpander::new_extended());
    ///     let preferences = Rc::new(LocaliserPreferences::default());
    ///     let mut localiser = Localiser::try_new(
    ///         &Rc::new(localisation_provider),
    ///         &icu_data_provider,
    ///         &language_tag_registry,
    ///         //Box::new(localisation_provider),
    ///         &command_registry,
    ///         &script_data_provider,
    ///         &locale_expander,
    ///         &preferences,
    ///         /*
    ///         true,
    ///         true,
    ///         "en-ZA",
    ///         */
    ///     )?;
    ///     /*
    ///     let mut localiser = Localiser::try_new(
    ///         &icu_data_provider, &language_tag_registry, Box::new( localisation_provider ),
    ///         &command_registry, true, true, "en-ZA",
    ///     )?;
    ///     let tag = language_tag_registry.tag("en-ZA").expect("Failed to normalise language tag.");
    ///     */
    ///     let lstring = localiser.literal/*_with_defaults*/(
    ///         "i18n_localiser",
    ///         "cache_entry",
    ///     )?;
    ///     assert_eq!(
    ///         lstring.0.as_str(),
    ///         "Unable to get the string for the collection ‘{collection}’ with the identifier ‘{identifier}’ as the \
    ///         cache entry requires values for formatting.",
    ///         "Check placeholder values."
    ///     );
    ///     Ok( () )
    /// }
    /// ```
    pub fn literal(
        &self,
        collection: &str,
        identifier: &str,
    ) -> Result<(RefCount<String>, RefCount<LanguageTag>), LocaliserError> {
        #[cfg(feature = "log")]
        debug!("Localiser is using literal_with_defaults().");

        self.actual_literal(
            collection,
            identifier,
            &self.language_tag,
            self.fallback,
            self.message_caching.is_some(),
        )
    }

    /// For the provided [`LocalisationData`], format the message using the
    /// specified language. Optionally passing `Some(bool)` specifies whether to
    /// fallback (`true`) to the default language tag of string identifier when
    /// there is no string pattern for the specified language. Optionally passing
    /// `Some(bool)` specifies whether the localiser should cache for reuse
    /// (`true`). Passing of `None` for either parameter indicates to use the
    /// `Localiser` instance preferences.
    ///
    /// # Examples
    ///
    /// ```
    /// // use i18n_lexer::{IcuDataProvider, DataProvider};
    /// use i18n_lexer::IcuDataProvider;
    /// use i18n_utility::{LanguageTagRegistry, LocalisationData, PlaceholderValue};
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_localiser::{
    ///     CommandRegistry, Localiser, LocaliserPreferences, script::DataProvider,
    /// };
    /// use icu_locale::LocaleExpander;
    /// use std::collections::HashMap;
    /// use std::rc::Rc;
    /// use std::error::Error;
    ///
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     //let icu_data_provider = Rc::new( IcuDataProvider::try_new( DataProvider::Internal )? );
    ///     let icu_data_provider = Rc::new(IcuDataProvider::Internal);
    ///     let language_tag_registry = Rc::new(LanguageTagRegistry::default());
    ///     let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
    ///         "./l10n/",
    ///         &language_tag_registry,
    ///         false,
    ///     )?);
    ///     //let localisation_provider = LocalisationProviderSqlite3::try_new(
    ///     //    "./l10n/", &language_tag_registry, false
    ///     //)?;
    ///     let command_registry = Rc::new(CommandRegistry::new());
    ///     let script_data_provider = Rc::new(DataProvider::new());
    ///     let locale_expander = Rc::new(LocaleExpander::new_extended());
    ///     let preferences = Rc::new(LocaliserPreferences::default());
    ///     let mut localiser = Localiser::try_new(
    ///         &Rc::new(localisation_provider),
    ///         &icu_data_provider,
    ///         &language_tag_registry,
    ///         //Box::new(localisation_provider),
    ///         &command_registry,
    ///         &script_data_provider,
    ///         &locale_expander,
    ///         &preferences,
    ///         /*
    ///         true,
    ///         true,
    ///         "en-ZA",
    ///         */
    ///     )?;
    ///     /*
    ///     let mut localiser = Localiser::try_new(
    ///         &icu_data_provider, &language_tag_registry, Box::new( localisation_provider ),
    ///         &command_registry, true, true, "en-ZA",
    ///     )?;
    ///     */
    ///     let tag = language_tag_registry.tag("en-ZA").expect("Failed to normalise language tag.");
    ///     let mut values = HashMap::<String, PlaceholderValue>::new();
    ///     values.insert(
    ///         "collection".to_string(),
    ///         PlaceholderValue::String( "i18n_localiser".to_string() )
    ///     );
    ///     values.insert(
    ///         "identifier".to_string(),
    ///         PlaceholderValue::String( "string_not_found".to_string() )
    ///     );
    ///     values.insert(
    ///         "language_tag".to_string(),
    ///         PlaceholderValue::String( "en-ZA".to_string() )
    ///     );
    ///     values.insert(
    ///         "fallback".to_string(),
    ///         PlaceholderValue::String( "true".to_string() )
    ///     );
    ///     let data = LocalisationData {
    ///         collection: "i18n_localiser".to_string(),
    ///         identifier: "string_not_found".to_string(),
    ///         values: Some( values ),
    ///     };
    ///     let lstring = localiser.format_localisation_data_with_language(
    ///         &data,
    ///         &tag,
    ///         None,
    ///         None
    ///     )?;
    ///     assert_eq!(
    ///         lstring.0.as_str(),
    ///         "No string was found for the collection ‘i18n_localiser’ with identifier ‘string_not_found’ for the language \
    ///         tag ‘en-ZA’. Fallback was used: True.",
    ///         "Check placeholder values."
    ///     );
    ///     Ok( () )
    /// }
    /// ```
    pub fn format_localisation_data_with_language(
        &self,
        data: &LocalisationData,
        language_tag: &RefCount<LanguageTag>,
        // true = fallback to default language, None = use the Localiser preference.
        fallback: Option<bool>,
        // true = cache the resultant Formatter for repeating use with different values.
        caching: Option<bool>,
    ) -> Result<(RefCount<String>, RefCount<LanguageTag>), LocaliserError> {
        #[cfg(feature = "log")]
        debug!("Localiser is using format_error().");

        let bool_fallback = fallback.unwrap_or(self.fallback);
        let bool_caching = caching.unwrap_or(self.message_caching.is_some());
        self.actual_format_localisation_data(data, language_tag, bool_fallback, bool_caching)
    }

    /// For the provided [`LocalisationData`], format the message using the
    /// `Localiser` instance preferences.
    ///
    /// # Examples
    ///
    /// ```
    /// // use i18n_lexer::{IcuDataProvider, DataProvider};
    /// use i18n_lexer::IcuDataProvider;
    /// use i18n_utility::{LanguageTagRegistry, LocalisationData, PlaceholderValue};
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_localiser::{
    ///     CommandRegistry, Localiser, LocaliserPreferences, script::DataProvider,
    /// };
    /// use icu_locale::LocaleExpander;
    /// use std::collections::HashMap;
    /// use std::rc::Rc;
    /// use std::error::Error;
    ///
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     //let icu_data_provider = Rc::new( IcuDataProvider::try_new( DataProvider::Internal )? );
    ///     let icu_data_provider = Rc::new(IcuDataProvider::Internal);
    ///     let language_tag_registry = Rc::new(LanguageTagRegistry::default());
    ///     let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
    ///         "./l10n/",
    ///         &language_tag_registry,
    ///         false,
    ///     )?);
    ///     //let localisation_provider = LocalisationProviderSqlite3::try_new(
    ///     //    "./l10n/", &language_tag_registry, false
    ///     //)?;
    ///     let command_registry = Rc::new(CommandRegistry::new());
    ///     let script_data_provider = Rc::new(DataProvider::new());
    ///     let locale_expander = Rc::new(LocaleExpander::new_extended());
    ///     let preferences = Rc::new(LocaliserPreferences::default());
    ///     let mut localiser = Localiser::try_new(
    ///         &Rc::new(localisation_provider),
    ///         &icu_data_provider,
    ///         &language_tag_registry,
    ///         //Box::new(localisation_provider),
    ///         &command_registry,
    ///         &script_data_provider,
    ///         &locale_expander,
    ///         &preferences,
    ///         /*
    ///         true,
    ///         true,
    ///         "en-ZA",
    ///         */
    ///     )?;
    ///     /*
    ///     let mut localiser = Localiser::try_new(
    ///         &icu_data_provider, &language_tag_registry, Box::new( localisation_provider ),
    ///         &command_registry, true, true, "en-ZA",
    ///     )?;
    ///     let tag = language_tag_registry.tag("en-ZA").expect("Failed to normalise language tag.");
    ///     */
    ///     let mut values = HashMap::<String, PlaceholderValue>::new();
    ///     values.insert(
    ///         "collection".to_string(),
    ///         PlaceholderValue::String( "i18n_localiser".to_string() )
    ///     );
    ///     values.insert(
    ///         "identifier".to_string(),
    ///         PlaceholderValue::String( "string_not_found".to_string() )
    ///     );
    ///     values.insert(
    ///         "language_tag".to_string(),
    ///         PlaceholderValue::String( "en-ZA".to_string() )
    ///     );
    ///     values.insert(
    ///         "fallback".to_string(),
    ///         PlaceholderValue::String( "true".to_string() )
    ///     );
    ///     let data = LocalisationData {
    ///         collection: "i18n_localiser".to_string(),
    ///         identifier: "string_not_found".to_string(),
    ///         values: Some( values ),
    ///     };
    ///     let lstring = localiser.format_localisation_data/*_with_defaults*/( &data ).unwrap();
    ///     assert_eq!(
    ///         lstring.0.as_str(),
    ///         "No string was found for the collection ‘i18n_localiser’ with identifier ‘string_not_found’ for the language \
    ///         tag ‘en-ZA’. Fallback was used: True.",
    ///         "Check placeholder values."
    ///     );
    ///     Ok( () )
    /// }
    /// ```
    pub fn format_localisation_data(
        &self,
        data: &LocalisationData,
    ) -> Result<(RefCount<String>, RefCount<LanguageTag>), LocaliserError> {
        #[cfg(feature = "log")]
        debug!("Localiser is using format_error_with_defaults().");

        self.actual_format_localisation_data(
            data,
            &self.language_tag,
            self.fallback,
            self.message_caching.is_some(),
        )
    }

    /// Format the provided error that implements the [`LocalisationErrorTrait`]
    /// trait. Optionally passing `Some(bool)` specifies whether to fallback
    /// (`true`) to the default language tag of string identifier when there is no
    /// string pattern for the specified language. Optionally passing `Some(bool)`
    /// specifies whether the localiser should cache for reuse (`true`). Passing of
    /// `None` for either parameter indicates to use the `Localiser` instance
    /// preferences.
    ///
    /// # Examples
    ///
    /// ```
    /// // use i18n_lexer::{IcuDataProvider, DataProvider};
    /// use i18n_lexer::IcuDataProvider;
    /// use i18n_utility::{LanguageTagRegistry, PlaceholderValue};
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_localiser::{
    ///     CommandRegistry, Localiser, LocaliserPreferences, script::DataProvider,
    ///     LocaliserError,
    /// };
    /// use icu_locale::LocaleExpander;
    /// use std::collections::HashMap;
    /// use std::rc::Rc;
    /// use std::error::Error;
    ///
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     //let icu_data_provider = Rc::new( IcuDataProvider::try_new( DataProvider::Internal )? );
    ///     let icu_data_provider = Rc::new(IcuDataProvider::Internal);
    ///     let language_tag_registry = Rc::new(LanguageTagRegistry::default());
    ///     let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
    ///         "./l10n/",
    ///         &language_tag_registry,
    ///         false,
    ///     )?);
    ///     //let localisation_provider = LocalisationProviderSqlite3::try_new(
    ///     //    "./l10n/", &language_tag_registry, false
    ///     //)?;
    ///     let command_registry = Rc::new(CommandRegistry::new());
    ///     let script_data_provider = Rc::new(DataProvider::new());
    ///     let locale_expander = Rc::new(LocaleExpander::new_extended());
    ///     let preferences = Rc::new(LocaliserPreferences::default());
    ///     let mut localiser = Localiser::try_new(
    ///         &Rc::new(localisation_provider),
    ///         &icu_data_provider,
    ///         &language_tag_registry,
    ///         //Box::new(localisation_provider),
    ///         &command_registry,
    ///         &script_data_provider,
    ///         &locale_expander,
    ///         &preferences,
    ///         /*
    ///         true,
    ///         true,
    ///         "en-ZA",
    ///         */
    ///     )?;
    ///     /*
    ///     let mut localiser = Localiser::try_new(
    ///         &icu_data_provider, &language_tag_registry, Box::new( localisation_provider ),
    ///         &command_registry, true, true, "en-ZA",
    ///     )?;
    ///     */
    ///     let tag = language_tag_registry.tag("en-ZA").expect("Failed to normalise language tag.");
    ///     let error = LocaliserError::StringNotFound(
    ///         "application".to_string(),
    ///         "not_exists".to_string(),
    ///         tag.as_str().to_string(),
    ///         false
    ///     );
    ///     let lstring = localiser.format_error_with_language(
    ///         &error, &tag, None, None
    ///     ).unwrap();
    ///     assert_eq!(
    ///         lstring.0.as_str(),
    ///         "LocaliserError::StringNotFound: ‘No string was found for the collection ‘application’ with identifier \
    ///         ‘not_exists’ for the language tag ‘en-ZA’. Fallback was used: False.’.",
    ///         "Check placeholder values."
    ///     );
    ///     Ok( () )
    /// }
    /// ```
    pub fn format_error_with_language(
        &self,
        error: &impl LocalisationErrorTrait,
        language_tag: &RefCount<LanguageTag>,
        // true = fallback to default language, None = use the Localiser preference.
        fallback: Option<bool>,
        // true = cache the resultant Formatter for repeating use with different values.
        caching: Option<bool>,
    ) -> Result<(RefCount<String>, RefCount<LanguageTag>), LocaliserError> {
        #[cfg(feature = "log")]
        debug!("Localiser is using format_error().");

        let bool_fallback = fallback.unwrap_or(self.fallback);
        let bool_caching = caching.unwrap_or(self.message_caching.is_some());
        let data = error.localisation_data();
        self.actual_format_localisation_data(&data, language_tag, bool_fallback, bool_caching)
    }

    /// Format the provided error that implements the [`LocalisationErrorTrait`]
    /// trait, using the `Localiser` instance preferences.
    ///
    /// # Examples
    ///
    /// ```
    /// // use i18n_lexer::{IcuDataProvider, DataProvider};
    /// use i18n_lexer::IcuDataProvider;
    /// use i18n_utility::{LanguageTagRegistry, PlaceholderValue};
    /// use i18n_provider_sqlite3::LocalisationProviderSqlite3;
    /// use i18n_localiser::{
    ///     CommandRegistry, Localiser, LocaliserPreferences, script::DataProvider,
    ///     LocaliserError,
    /// };
    /// use icu_locale::LocaleExpander;
    /// use std::collections::HashMap;
    /// use std::rc::Rc;
    /// use std::error::Error;
    ///
    /// fn main() -> Result<(), Box<dyn Error>> {
    ///     //let icu_data_provider = Rc::new( IcuDataProvider::try_new( DataProvider::Internal )? );
    ///     let icu_data_provider = Rc::new(IcuDataProvider::Internal);
    ///     let language_tag_registry = Rc::new(LanguageTagRegistry::default());
    ///     let localisation_provider = Box::new(LocalisationProviderSqlite3::try_new(
    ///         "./l10n/",
    ///         &language_tag_registry,
    ///         false,
    ///     )?);
    ///     //let localisation_provider = LocalisationProviderSqlite3::try_new(
    ///     //    "./l10n/", &language_tag_registry, false
    ///     //)?;
    ///     let command_registry = Rc::new(CommandRegistry::new());
    ///     let script_data_provider = Rc::new(DataProvider::new());
    ///     let locale_expander = Rc::new(LocaleExpander::new_extended());
    ///     let preferences = Rc::new(LocaliserPreferences::default());
    ///     let mut localiser = Localiser::try_new(
    ///         &Rc::new(localisation_provider),
    ///         &icu_data_provider,
    ///         &language_tag_registry,
    ///         //Box::new(localisation_provider),
    ///         &command_registry,
    ///         &script_data_provider,
    ///         &locale_expander,
    ///         &preferences,
    ///         /*
    ///         true,
    ///         true,
    ///         "en-ZA",
    ///         */
    ///     )?;
    ///     /*
    ///     let mut localiser = Localiser::try_new(
    ///         &icu_data_provider, &language_tag_registry, Box::new( localisation_provider ),
    ///         &command_registry, true, true, "en-ZA",
    ///     )?;
    ///     */
    ///     let tag = language_tag_registry.tag("en-ZA").expect("Failed to normalise language tag.");
    ///     let error = LocaliserError::StringNotFound(
    ///         "application".to_string(),
    ///         "not_exists".to_string(),
    ///         tag.as_str().to_string(),
    ///         false
    ///     );
    ///     let lstring = localiser.format_error/*_with_defaults*/( &error ).unwrap();
    ///     assert_eq!(
    ///         lstring.0.as_str(),
    ///         "LocaliserError::StringNotFound: ‘No string was found for the collection ‘application’ with identifier \
    ///         ‘not_exists’ for the language tag ‘en-ZA’. Fallback was used: False.’.",
    ///         "Check placeholder values."
    ///     );
    ///     Ok( () )
    /// }
    /// ```
    pub fn format_error(
        &self,
        error: &impl LocalisationErrorTrait,
    ) -> Result<(RefCount<String>, RefCount<LanguageTag>), LocaliserError> {
        #[cfg(feature = "log")]
        debug!("Localiser is using format_error_with_defaults().");

        let data = error.localisation_data();
        self.actual_format_localisation_data(
            &data,
            &self.language_tag,
            self.fallback,
            self.message_caching.is_some(),
        )
    }

    /// Returns the script data for the default language tag.
    ///
    /// [`None`] indicates there is no script data for the language tag.
    pub fn script_data(&self) -> &Option<ScriptData> {
        &self.language_script_data
    }

    /// Remove stale entries from the message cache.
    pub fn remove_stale_cache_entries(&mut self) {
        if let Some(lifetime) = self.message_caching {
            let expires = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs()
                - lifetime;

            #[cfg(not(feature = "sync"))]
            let mut binding = self.cache.borrow_mut();

            #[cfg(feature = "sync")]
            let mut binding = self.cache.write().unwrap();

            let _ = binding.extract_if(|_k, v| v.1 < expires);
        }
    }

    //
    // Internal methods
    //

    // For the specified string identifier, format a string for the specified
    // language tag with the supplied values for the placeholders. Optionally
    // specify whether to fallback to the default language tag of string identifier
    // when there is no string pattern for the specified language. Optionally
    // specify whether the parsed string should be cache for reuse.
    fn actual_format(
        &self,
        collection: &str,
        identifier: &str,
        values: &HashMap<String, PlaceholderValue>,
        language_tag: &RefCount<LanguageTag>,
        // true = fallback to default language.
        fallback: bool,
        // true = cache the resultant Formatter for repeating use with different values.
        caching: bool,
    ) -> Result<(RefCount<String>, RefCount<LanguageTag>), LocaliserError> {
        let mut combined = collection.to_string();
        combined.push('/');
        combined.push_str(identifier.as_ref());
        {
            #[cfg(not(feature = "sync"))]
            let mut binding = self.cache.borrow_mut();

            #[cfg(feature = "sync")]
            let mut binding = self.cache.write().unwrap();

            if let Some(result) = binding.get_mut(&combined) {
                result.1 = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                return match &result.0 {
                    CacheData::Localised(string, tag) => {
                        Ok((RefCount::clone(string), RefCount::clone(tag)))
                    }

                    #[cfg(not(feature = "sync"))]
                    CacheData::Formatter(formatter, tag) => {
                        match formatter.borrow_mut().format(values) {
                            Err(error) => Err(LocaliserError::Formatter(error)),
                            Ok(localised) => Ok((RefCount::new(localised), RefCount::clone(tag))),
                        }
                    }

                    #[cfg(feature = "sync")]
                    CacheData::Formatter(formatter, tag) => {
                        match formatter.write().unwrap().format(self, values) {
                            Err(error) => Err(LocaliserError::Formatter(error)),
                            Ok(localised) => Ok((RefCount::new(localised), RefCount::clone(&tag))),
                        }
                    }
                };
            }
        }

        // Not in cache.
        // Get message string for specified language, though returned
        // `(String, RefCount<LanguageTag>)` may be for another language.
        let localised =
            match self
                .localisation_provider
                .message(collection, identifier, language_tag)?
            {
                Some(result) => result,
                None => {
                    if !fallback {
                        return Err(LocaliserError::StringNotFound(
                            collection.to_string(),
                            identifier.to_string(),
                            language_tag.as_str().to_string(),
                            false,
                        ));
                    }
                    let default_language = &self
                        .localisation_provider
                        .collection_details(collection.as_ref())?
                        .language;
                    //.default;
                    match self.localisation_provider./*string*/message(
                        collection.as_ref(),
                        identifier.as_ref(),
                        default_language,
                    )? {
                        Some(result) => result,
                        None => {
                            return Err(LocaliserError::StringNotFound(
                                collection.to_string(),
                                identifier.to_string(),
                                language_tag.as_str().to_owned(),
                                true,
                            ));
                        }
                    }
                }
            };

        // Tokenise the pattern string.
        // If string is empty, skip over formatter, simply cache (if allowed) and
        // return the empty string.
        // If pattern string has no grammar syntax characters, simply cache (if allowed)
        // and return the string.
        if localised.0.is_empty() {
            let string = RefCount::new(localised.0);
            if caching {
                self.add_string_to_cache(combined, &string, &localised.1);
                return Ok((string, localised.1));
            }
            return Ok((string, localised.1));
        }
        let mut formatter =
            match Formatter::try_new_with_localiser(self, localised.0.as_str(), &localised.1) {
                Ok(value) => value,
                Err(error) => match error {
                    FormatterError::NoGrammar => {
                        // No grammar syntax was found, thus a literal string.
                        let string = RefCount::new(localised.0);
                        if caching {
                            self.add_string_to_cache(combined, &string, &localised.1);
                            return Ok((string, localised.1));
                        }
                        return Ok((string, localised.1));
                    }
                    _ => return Err(LocaliserError::Formatter(error)),
                },
            };

        // If caching is not allowed, simple use `Formatter` to get the
        // (String, RefCount<LanguageTag>).
        if !caching {
            let localised = formatter.format(values)?;
            return Ok((RefCount::new(localised), RefCount::clone(language_tag)));
        }

        // Cache the `Formatter`.
        {
            #[cfg(feature = "log")]
            debug!("Caching formatting string.");

            #[cfg(not(feature = "sync"))]
            let mut binding = self.cache.borrow_mut();

            #[cfg(feature = "sync")]
            let mut binding = self.cache.write().unwrap();

            binding.insert(
                combined.clone(),
                (
                    CacheData::Formatter(MutCell::new(formatter), RefCount::clone(language_tag)),
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                ),
            );
        }

        // Get `Formatter` and use it to get the (String, RefCount<LanguageTag>).
        #[cfg(not(feature = "sync"))]
        let mut binding = self.cache.borrow_mut();

        #[cfg(feature = "sync")]
        let mut binding = self.cache.write().unwrap();

        let result = binding.get_mut(&combined).unwrap();
        result.1 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        match &result.0 {
            // This branch should never be reached.
            CacheData::Localised(_, _) => Err(LocaliserError::NeverReached),

            #[cfg(not(feature = "sync"))]
            CacheData::Formatter(formatter, tag) => match formatter.borrow_mut().format(values) {
                Err(error) => Err(LocaliserError::Formatter(error)),
                Ok(localised) => Ok((RefCount::new(localised), RefCount::clone(tag))),
            },

            #[cfg(feature = "sync")]
            CacheData::Formatter(formatter, tag) => {
                match formatter.write().unwrap().format(values) {
                    Err(error) => Err(LocaliserError::Formatter(error)),
                    Ok(localised) => Ok((RefCount::new(localised), RefCount::clone(tag))),
                }
            }
        }
    }

    // Simply get the language string without any formatting being done.
    fn actual_literal(
        &self,
        collection: &str,
        identifier: &str,
        language_tag: &RefCount<LanguageTag>,
        // true = fallback to default language, None = use the Localiser preference.
        fallback: bool,
        // true = cache the resultant Formatter for repeating use with different values.
        caching: bool,
    ) -> Result<(RefCount<String>, RefCount<LanguageTag>), LocaliserError> {
        let mut combined = collection.to_string();
        combined.push('/');
        combined.push_str(identifier);
        {
            #[cfg(not(feature = "sync"))]
            let binding = self.cache.borrow();

            #[cfg(feature = "sync")]
            let binding = self.cache.read().unwrap();

            if let Some(result) = binding.get(&combined) {
                return match &result.0 {
                    CacheData::Localised(string, tag) => {
                        Ok((RefCount::clone(string), RefCount::clone(tag)))
                    }
                    CacheData::Formatter(_formatter, _tag) => Err(LocaliserError::CacheEntry(
                        collection.to_string(),
                        identifier.to_string(),
                    )),
                };
            }
        }

        // Not in cache.
        // Get pattern string for specified language, though returned
        // `(String, RefCount<LanguageTag>)` may be for another language.
        let localised =
            match self
                .localisation_provider
                .message(collection, identifier, language_tag)?
            {
                Some(result) => result,
                None => {
                    if !fallback {
                        return Err(LocaliserError::StringNotFound(
                            collection.to_string(),
                            identifier.to_string(),
                            language_tag.as_str().to_string(),
                            false,
                        ));
                    }
                    let default_language = &self
                        .localisation_provider
                        .collection_details(collection.as_ref())?
                        .language;
                    match self.localisation_provider.message(
                        collection.as_ref(),
                        identifier.as_ref(),
                        default_language,
                    )? {
                        Some(result) => result,
                        None => {
                            return Err(LocaliserError::StringNotFound(
                                collection.to_string(),
                                identifier.to_string(),
                                language_tag.as_str().to_owned(),
                                true,
                            ));
                        }
                    }
                }
            };

        // Since pattern string is treated as literal, simply cache (if allowed) and
        // return the string.
        let string = RefCount::new(localised.0);
        if caching {
            self.add_string_to_cache(combined, &string, &localised.1);
        }
        Ok((string, RefCount::clone(&localised.1)))
    }

    fn actual_format_localisation_data(
        &self,
        data: &LocalisationData,
        language_tag: &RefCount<LanguageTag>,
        // true = fallback to default language
        fallback: bool,
        // true = cache the resultant Formatter for repeating use with different values.
        caching: bool,
    ) -> Result<(RefCount<String>, RefCount<LanguageTag>), LocaliserError> {
        Ok(if let Some(values) = &data.values {
            let mut values_new = HashMap::<String, PlaceholderValue>::new();
            for (placeholder, value) in values {
                match value {
                    PlaceholderValue::LocalisationData(inner) => {
                        let localised = self.actual_format_localisation_data(
                            inner,
                            language_tag,
                            fallback,
                            caching,
                        )?;
                        let _ = values_new.insert(
                            placeholder.clone(),
                            PlaceholderValue::Localised(localised.0, localised.1),
                        );
                    }
                    _ => {
                        let _ = values_new.insert(placeholder.to_string(), value.clone());
                    }
                }
            }
            self.actual_format(
                data.collection.as_str(),
                data.identifier.as_str(),
                &values_new,
                language_tag,
                fallback,
                caching,
            )?
        } else {
            self.actual_literal(
                data.collection.as_str(),
                data.identifier.as_str(),
                language_tag,
                fallback,
                caching,
            )?
        })
    }

    fn add_string_to_cache(
        &self,
        combined: String,
        string: &RefCount<String>,
        tag: &RefCount<LanguageTag>,
    ) {
        #[cfg(feature = "log")]
        debug!("Caching literal string.");

        // Language tag does exist in cache
        #[cfg(not(feature = "sync"))]
        let mut binding = self.cache.borrow_mut();

        #[cfg(feature = "sync")]
        let mut binding = self.cache.write().unwrap();

        binding.insert(
            combined,
            (
                CacheData::Localised(RefCount::clone(string), RefCount::clone(tag)),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            ),
        );
    }
}

/// A bag of various preferences, where one can individually set values to
/// override the localiser's defaults.
///
/// A value of `None` indicates to use the localiser default value; else
/// `Some(...)` indicates to use the supplied value to override the default
/// value.
///
/// `formatter_constants`: Use these constant values for ICU4X date time
///   formatter, when certain fields are missing in placeholder values for
///   patterns.
///
/// `formatter_preferences`: Display the specified fields for dates, times,
///   duration, and decimal digits.
///
/// `fallback`: Passing `true` means that if a message is missing for a specific
///   language, try the broader language group for a message.
///
/// `caching`: An unsigned integer represents the lifetime in seconds of items
///   in the localiser's cache.
///
/// `language_tag`: To change the default language for the localiser.
#[derive(Default)]
pub struct LocaliserPreferences {
    pub formatter_constants: Option<RefCount<FormatterConstants>>,
    pub formatter_preferences: Option<RefCount<FormatterPreferences>>,
    pub fallback: Option<bool>,
    pub caching: Option<u64>,
    pub language_tag: Option<RefCount<LanguageTag>>,
}

/// Returns the script data for the supplied language tag.
///
/// [`None`] indicates there is no script data for the language tag.
pub fn script_data_for_language_tag(
    tag: &RefCount<LanguageTag>,
    script_data_provider: &RefCount<DataProvider>,
    locale_expander: &RefCount<LocaleExpander>,
) -> Option<ScriptData> {
    let tag = tag.as_str();

    #[cfg(feature = "icu_extended")]
    {
        let mut locale = Locale::try_from_bytes(tag.as_bytes()).unwrap();
        if let Some(script) = locale.id.script {
            script_data_provider
                .get(locale.id.script.unwrap().as_str())
                .cloned()
        } else {
            match locale_expander.maximize(locale.as_mut()) {
                TransformResult::Modified => script_data_provider
                    .get(locale.id.script.unwrap().as_str())
                    .cloned(),
                TransformResult::Unmodified => None,
            }
        }
    }

    #[cfg(not(feature = "icu_extended"))]
    {
        let mut identifier = LanguageIdentifier::try_from_str(tag).unwrap();
        if let Some(script) = identifier.script {
            script_data_provider.get(script.as_str()).cloned()
        } else {
            match locale_expander.maximize(&mut identifier) {
                TransformResult::Modified => script_data_provider
                    .get(identifier.script.unwrap().as_str())
                    .cloned(),
                TransformResult::Unmodified => None,
            }
        }
    }
}

//
// ----- Internal structs, enums, etc
//

#[derive(Clone)]
enum CacheData {
    Localised(RefCount<String>, RefCount<LanguageTag>),
    Formatter(MutCell<Formatter>, RefCount<LanguageTag>),
}
