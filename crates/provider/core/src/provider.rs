// This file is part of `i18n_provider-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_provider-rizzen-yazston` crate.

#[cfg(doc)]
use std::rc::Rc;

use crate::ProviderError;
use i18n_utility::LanguageTag;
use std::collections::HashMap;

#[cfg(not(feature = "sync"))]
use std::rc::Rc as RefCount;

#[cfg(feature = "sync")]
#[cfg(target_has_atomic = "ptr")]
use std::sync::Arc as RefCount;

/// A trait for retrieving localisation strings from a data repository via a
/// provider that implements the trait methods: `message()`, `message()` and
/// `message_exact_match()`. In addition, there are other trait methods for
/// retrieving the default language for a collection and the supported languages
/// for the entire data repository, the collection, and the identifier,
/// respectively.
///
/// The parameter `collection` is simply a collection of `identifier`s typically
/// representing a dependent library (simply using the crate's name), though it
/// can also be application data grouped into collections. Within a data
/// repository,  all `collection`s must be unique to avoid `identifier`s
/// clashing across different collections.
///
/// The parameter `identifier` is a unique name given to a localisation language
/// message that expresses the same meaning across the supported languages.
///
/// Both the `collection` and the `identifier` may consist of Unicode characters
/// not having the properties of either Unicode's Pattern_Syntax or
/// Pattern_White_Space ([UAX #31]).
///
/// For an implementation example, see the
/// `i18n_provider_sqlite3-rizzen-yazston` crate, which uses SSLite3 for its
/// data store.
///
/// [UAX #31]: https://www.unicode.org/reports/tr31/
pub trait LocalisationProviderTrait {
    /// Obtain a localisation string ([`(String, RefCount<LanguageTag>)`]) from the
    /// data repository for the provided parameters, though if not finding an exact
    /// match, then search using similar language tags; else [`None`] is returned,
    /// indicating the provider has no possible match.
    ///
    /// The provider must remove the rightmost subtag sequentially until finding a
    /// string that matches the truncated language tag or no more subtags remain, at
    /// which point the result is `None` (not found).
    ///
    /// If more than one string matches the requested tag, then only one string is
    /// returned. This trait does not specify how the string is to be selected for
    /// return, so that varied results may occur. Look at the `messages()` method
    /// to obtain all the strings that match the requested tag.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository.
    fn message(
        &self,
        collection: &str,
        identifier: &str,
        language_tag: &RefCount<LanguageTag>,
    ) -> Result<Option<(String, RefCount<LanguageTag>)>, ProviderError>;

    /// Obtain a localisation string
    /// `(`[`String`]`, `[`Rc`]`<`[`LanguageTag`]`>)` only if there is an exact
    /// match in the data repository for the provided parameters, else [`None`]
    /// returned indicating no match was found.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository.
    fn message_exact_match(
        &self,
        collection: &str,
        identifier: &str,
        language_tag: &RefCount<LanguageTag>,
    ) -> Result<Option<(String, RefCount<LanguageTag>)>, ProviderError>;

    /// Similar to `message()`, except that the provider returns all the strings
    /// matching the requested tag.
    ///
    /// An empty [`Vec`] returned indicates the provider has no match.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository.
    fn messages(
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
    fn collection_details(&self, collection: &str) -> Result<&CollectionDetails, ProviderError>;

    /// Obtain the information details [`RepositoryDetails`] of the provider's
    /// repository.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository.
    fn repository_details(&self) -> Result<&RepositoryDetails, ProviderError>;

    /// Obtain the repository's primary language.
    ///
    /// Note: When calling this function `repository_language()` MUST NOT depend
    /// on the repository details to be available.
    ///
    /// Note: [`RepositoryDetails::language`] MUST be the same language as
    /// returned by this function `repository_language()`.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository.
    fn repository_language(&self) -> Result<RefCount<LanguageTag>, ProviderError>;

    /// Obtain a list of language tags found in the repository.
    ///
    /// Return of [`ProviderError`] indicates there was an error in accessing the
    /// data repository.
    fn languages(&self) -> Result<&Vec<RefCount<LanguageTag>>, ProviderError>;
}

/// Contains a list of available languages for a collection identifier in the
/// provider's repository, each represented by a message. Also provides the
/// default language of the identifier.
#[derive(Debug)]
pub struct IdentifierDetails {
    /// The list of available languages for the identifier.
    pub languages: Vec<RefCount<LanguageTag>>,
    /// The default language for the identifier.
    pub language: RefCount<LanguageTag>,
}

/// Contains a list of available languages of a collection in the provider's
/// repository. For each language, the provider returns a message count, a ratio
/// relative to the default language, and a contributors list. The default
/// language is indicated, along with the total number of messages found for the
/// collection.
#[derive(Debug)]
pub struct CollectionDetails {
    /// The list of available languages for the collection.
    pub languages: HashMap<RefCount<LanguageTag>, LanguageData>,
    /// The default language of the collection.
    pub language: RefCount<LanguageTag>,
    /// The total number of messages for the collection.
    pub total_strings: usize,
    /// The unique list of all the contributors of the collection.
    pub contributors: Vec<String>,
}

/// Data about an available language of a collection in the provider's
/// repository.
#[derive(Debug)]
pub struct LanguageData {
    /// The number of messages for this language.
    pub count: usize,
    /// The ratio between this language and the default language of the collection.
    pub ratio: f32,
    /// The list of contributors for this language.
    pub contributors: Vec<String>,
}

/// Contains a list of available languages in the provider's repository. The
/// default language is indicated, along with the total number of strings and
/// all the contributors for localisation.
#[derive(Debug)]
pub struct RepositoryDetails {
    /// The unique list of all the collections' languages.
    pub languages: HashMap<RefCount<LanguageTag>, LanguageData>,
    /// The default language of repository, usually the application collection.
    pub language: RefCount<LanguageTag>,
    /// The total number of localisation messages of all the collections.
    pub total_strings: usize,
    /// The list of collections.
    pub collections: Vec<String>,
    /// The unique list of all the contributors of all the collections.
    pub contributors: Vec<String>,
}
