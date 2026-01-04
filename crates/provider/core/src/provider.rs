// This file is part of `i18n_provider-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_provider-rizzen-yazston` crate.

use crate::ProviderError;
use i18n_utility::LanguageTag; //{LanguageTag, TaggedString};
use std::collections::HashMap;

#[cfg(not(feature = "sync"))]
use std::rc::Rc as RefCount;

#[cfg(feature = "sync")]
#[cfg(target_has_atomic = "ptr")]
use std::sync::Arc as RefCount;

/// A trait for retrieving language strings from a localisation data repository
/// via a provider that implements the trait methods: `strings()` and
/// `string()`. In addition, there are other trait methods for retrieving the
/// default language for a collection, and supported languages for entire
/// repository, collection and identifier respectively.
///
/// The parameter `collection` is simply a collection of `identifier`s typically
/// representing a dependant library (simply using the crate's name), though can
/// also be application data grouped into collections. Within a data repository
/// all `collection`s must be unique to avoid `identifier`s clashing from
/// different collections.
///
/// The parameter `identifier` is an unique name given to a collection of
/// localisation language strings, that expresses the same meaning across the
/// supported languages.
///
/// Both the `collection` and the `identifier` may consist of Unicode characters
/// not having the properties of either Unicode's Pattern_Syntax or
/// Pattern_White_Space ([UAX #31]).
///
/// For an implementation example, see the
/// `i18n_provider_sqlite3-rizzen-yazston` crate, which uses Sqlite3 for its
/// data store.
///
/// [UAX #31]: https://www.unicode.org/reports/tr31/
pub trait LocalisationProviderTrait {
    /// Obtain a localisation string ([`TaggedString`]) from the data repository for
    /// the provided parameters, though if an exact match is not found then search
    /// using similar language tags, else [`None`] returned indicating no possible
    /// match was found.
    ///
    /// If no string is found for the requested tag, the provider must remove the
    /// right most subtag sequentially until either a match is found or there are no
    /// more subtags remaining, at which the result is `None` (not found).
    ///
    /// If more than one string matches the requested tag, then only one string is
    /// returned. This trait does not specify how the string is to be selected to be
    /// returned, thus varied results may be experienced. Look at `strings()` method
    /// to obtain all the strings, that matches the requested tag.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository.
    fn string(
        &self,
        collection: &str,
        identifier: &str,
        language_tag: &RefCount<LanguageTag>,
    ) -> Result<Option<(String, RefCount<LanguageTag>)>, ProviderError>;

    /// Obtain a localisation string ([`TaggedString`]) only if there is an exact
    /// match in the data repository for the provided parameters, else [`None`]
    /// returned indicating no match was found.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository.
    fn string_exact_match(
        &self,
        collection: &str,
        identifier: &str,
        language_tag: &RefCount<LanguageTag>,
    ) -> Result<Option<(String, RefCount<LanguageTag>)>, ProviderError>;

    /// Similar to `string()`, except all the strings are returned for the matching
    /// requested tag.
    ///
    /// Empty [`Vec`] returned indicates no match was found.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository.
    fn strings(
        &self,
        collection: &str,
        identifier: &str,
        language_tag: &RefCount<LanguageTag>,
    ) -> Result<Vec<(String, RefCount<LanguageTag>)>, ProviderError>;

    /// Obtain the information details [`IdentifierDetails`] of an identifier within
    /// a collection.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository.
    fn identifier_details(
        &self,
        collection: &str,
        identifier: &str,
    ) -> Result<IdentifierDetails, ProviderError>;

    /// Obtain the information details [`CollectionDetails`] of a collection.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository.
    fn collection_details(
        &self,
        collection: &str,
    ) -> Result<RefCount<CollectionDetails>, ProviderError>;

    /// Obtain the information details [`RepositoryDetails`] of the provider's
    /// repository.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository.
    fn repository_details(&self) -> Result<RefCount<RepositoryDetails>, ProviderError>;
}

/// Contains a list of available languages for an identifier of a collection in
/// the provider's repository, where there exists a string for the language. The
/// default language of the identifier is also provided.
#[derive(Debug)]
pub struct IdentifierDetails {
    // The list of available languages for the identifier.
    pub languages: Vec<RefCount<LanguageTag>>,
    // The default language for the identifier.
    pub default: RefCount<LanguageTag>,
}

/// Contains a list of available languages of a collection in the provider's
/// repository. For each language: a string count, ratio against the default
/// language, and contributors list is provided. The default language is
/// indicated, and also total number of strings found for the collection.
#[derive(Debug)]
pub struct CollectionDetails {
    // The list of available languages for the collection.
    pub languages: HashMap<RefCount<LanguageTag>, LanguageData>,
    // The default language of the collection.
    pub default: RefCount<LanguageTag>,
    // The total number of strings for the collection.
    pub total_strings: usize,
}

/// Data about an available language of a collection in the provider's
/// repository.
#[derive(Debug)]
pub struct LanguageData {
    // The number of strings for this language.
    pub count: usize,
    // The ratio between this language and the default language of the collection.
    pub ratio: f32,
    // The list of contributors for this language.
    pub contributors: Vec<String>,
}

/// Contains a list of available languages in the provider's repository. The
/// default language is indicated, also total number of strings, and all the
/// contributors for localisation.
///
/// Note: If there is no default language (default contains `None`), then the
/// ratios of the languages will all be 0.0.
#[derive(Debug)]
pub struct RepositoryDetails {
    // The unique list of all the collections' languages.
    pub languages: HashMap<RefCount<LanguageTag>, LanguageData>,
    // The default language of repository, usually the application collection.
    pub default: Option<RefCount<LanguageTag>>,
    // The total number of localisation strings of all the collections.
    pub total_strings: usize,
    // The list of collections.
    pub collections: Vec<String>,
    // The unique list of all the contributors of all the collections.
    pub contributors: Vec<String>,
}
