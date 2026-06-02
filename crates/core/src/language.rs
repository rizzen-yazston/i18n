// This file is part of `i18n_core-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_core-rizzen-yazston` crate.

#![allow(unexpected_cfgs)]

#[cfg(all(not(feature = "icu_compiled_data"), not(feature = "icu_buffer"),))]
compile_error!(
    "At least 1 feature (\"icu_compiled_data\", \"icu_buffer\") must be enabled \
    for this crate."
);

use crate::LanguageTagRegistryError;

#[cfg(not(feature = "icu_locale_extend"))]
use icu_locale::{LanguageIdentifier as IcuLanguage, Locale};

#[cfg(feature = "icu_locale_extend")]
use icu_locale::Locale as IcuLanguage;

use icu_locale::{LocaleCanonicalizer, TransformResult};

#[cfg(not(feature = "sync"))]
use std::cell::RefCell as MutCell;

#[cfg(not(feature = "sync"))]
use std::rc::Rc as RefCount;

#[cfg(feature = "sync")]
#[cfg(target_has_atomic = "ptr")]
use std::sync::{Arc as RefCount, Mutex as MutCell};

use std::collections::HashMap;

#[cfg(doc)]
use icu_locale::LanguageIdentifier;

#[cfg(doc)]
use std::sync::{Arc, Mutex};

#[cfg(doc)]
use std::rc::Rc;

#[cfg(doc)]
use std::cell::RefCell;

/// Registry for holding the __well-formed__ [BCP 47 Language Tag] strings,
/// canonicalised strings (__valid__ and __canonical__) and the `ICU4X`
/// [`LanguageIdentifier`] or [`Locale`] (using the Cargo feature
/// `icu_locale_extend`) instances.
///
/// The purpose of the registry is to reduce the need to parse language tags
/// repeatedly by storing the __well-formed__ language tag against the requested
/// language tag.
///
/// Either the [`icu_locale`] crate or the `icu` meta-crate provides the
/// `LanguageIdentifier` or `Locale` type. These two crates are part of the
/// [ICU4X] project developed by the [Unicode Consortium].
///
/// Note: ICU4X no longer supports normalising of the underscore (`_`) and will
/// result in an ICU4X parsing error. However, the language tag registry will
/// convert underscores to hyphens (`-`) by setting `underscore: Some(true)` in
/// [`LanguageTagRegistryPreferences`] and passing the preferences to
/// [`LanguageTagRegistry::new_with_preferences()`].
///
/// When enabling the `sync` Cargo feature, the compiler will use [`Arc`]
/// instead of [`Rc`] for the return types and parameters of various functions
/// that use reference-counted types.
///
/// # Examples
///
/// ```
/// use std::rc::Rc;
/// use i18n_core::LanguageTagRegistry;
///
/// let registry = LanguageTagRegistry::default();
/// let result = registry.normalise("en-ZA").expect("Failed to parse language tag.");
/// let tags = registry.list_normalised().iter().count();
///
/// assert_eq!(result.as_str(), "en-ZA", "Did not parse en-ZA to en-ZA BCP 47 format.");
/// assert_eq!(tags, 1, "Supposed to be 1 entries: en-ZA.");
/// ```
///
/// [`icu_locale`]: icu_locale
/// [ICU4X]: https://github.com/unicode-org/icu4x
/// [Unicode Consortium]: https://home.unicode.org/
/// [`LanguageIdentifier`]: icu_locale::LanguageIdentifier
/// [`Locale`]: icu_locale::Locale
/// [BCP 47 Language Tag]: https://www.rfc-editor.org/rfc/bcp/bcp47.txt
#[allow(clippy::type_complexity)]
pub struct LanguageTagRegistry {
    // Normalised language tags (just __well-formed__).
    // Key: input, Value: normalised
    normalised: MutCell<HashMap<RefCount<String>, RefCount<String>>>,

    // Reverse normalised language tags (just __well-formed__).
    // Key: normalised, Value: input
    reverse_normalised: MutCell<HashMap<RefCount<String>, Vec<RefCount<String>>>>,

    // Canonicalised language tags (__well-formed__, __valid__ and __canonical__).
    // Key: normalised, Value: canonicalised
    canonicalised: MutCell<HashMap<RefCount<String>, RefCount<String>>>,

    // Reverse canonicalised language tags (__well-formed__, __valid__ and
    // __canonical__).
    // Key: canonicalised, Value: normalised
    reverse_canonicalised: MutCell<HashMap<RefCount<String>, Vec<RefCount<String>>>>,

    // The cache of `LanguageIdentifier` or `Locale` instances.
    icu: MutCell<HashMap<RefCount<String>, RefCount<IcuLanguage>>>,

    // Indicates whether the underscore is to be supported.
    // `true` indicates the underscore to be converted to hyphen prior to calling
    // the ICU4X locale parsers.
    underscore: bool,

    // The locale canonicaliser.
    canonicaliser: RefCount<LocaleCanonicalizer>,
}

impl LanguageTagRegistry {
    #[cfg(feature = "icu_compiled_data")]
    /// Create a `LanguageTagRegistry` instance with a basic [`LocaleCanonicalizer`]
    /// using compiled data.
    ///
    /// Note: Passing tags with underscores (`_`) will result in ICU4X parsing
    /// errors.
    ///
    /// __Enabled with the `icu_compiled_data` Cargo feature.__
    ///
    /// # Examples
    ///
    /// ```
    /// use std::rc::Rc;
    /// use i18n_core::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::new();
    /// let result = registry.normalise("en-ZA").expect("Failed to parse language tag.");
    /// let tags = registry.list_normalised().iter().count();
    ///
    /// assert_eq!(result.as_str(), "en-ZA", "Did not parse en-ZA to en-ZA BCP 47 format.");
    /// assert_eq!(tags, 1, "Supposed to be 1 entries: en-ZA.")
    /// ```
    pub fn new() -> Self {
        Self::new_with_preferences(LanguageTagRegistryPreferences::default())
    }

    #[cfg(feature = "icu_compiled_data")]
    /// Create a `LanguageTagRegistry` instance using the
    /// [`LanguageTagRegistryPreferences`].
    ///
    /// __Enabled with the `icu_compiled_data` Cargo feature.__
    ///
    /// # Examples
    ///
    /// ```
    /// use std::rc::Rc;
    /// use i18n_core::{LanguageTagRegistry, LanguageTagRegistryPreferences};
    ///
    /// let registry = LanguageTagRegistry::new_with_preferences(LanguageTagRegistryPreferences {
    ///     underscore: Some(true),
    ///     canonicaliser: None,
    /// });
    /// registry.normalise("en_za").expect("Failed to parse language tag.");
    /// registry.canonicalise("ja-Latn-fonipa-hepburn-heploc").expect("Failed to canonicalise.");
    /// let all = registry.list_final().iter().count();
    /// assert_eq!(
    ///     all, 2,
    ///     "Supposed to be 2 entries: en-ZA and ja-Latn-alalc97-fonipa."
    /// );
    /// ```
    pub fn new_with_preferences(preferences: LanguageTagRegistryPreferences) -> Self {
        let canonicaliser = preferences.canonicaliser.unwrap_or(
            #[cfg(not(feature = "icu_locale_extend"))]
            RefCount::new(LocaleCanonicalizer::new_common()),
            #[cfg(feature = "icu_locale_extend")]
            RefCount::new(LocaleCanonicalizer::new_extended()),
        );
        Self {
            normalised: MutCell::new(HashMap::new()),
            reverse_normalised: MutCell::new(HashMap::new()),
            canonicalised: MutCell::new(HashMap::new()),
            reverse_canonicalised: MutCell::new(HashMap::new()),
            icu: MutCell::new(HashMap::new()),
            underscore: preferences.underscore.unwrap_or(false),
            canonicaliser,
        }
    }

    /// Create `LanguageTagRegistry` instance using a
    /// `&`[`Rc`]`<`[`LocaleCanonicalizer`]`>` and [`bool`] to indicate whether the
    /// underscores (`_`) convert to hyphens (`-`).
    ///
    /// # Examples
    ///
    /// ```
    /// use icu_locale::LocaleCanonicalizer;
    /// use std::rc::Rc;
    /// use i18n_core::LanguageTagRegistry;
    ///
    /// let canonicaliser = Rc::new(LocaleCanonicalizer::new_extended());
    /// let registry = LanguageTagRegistry::new_with_canonicaliser_with_underscore(&canonicaliser, true);
    /// registry.normalise("en_za").expect("Failed to parse language tag.");
    /// registry.canonicalise("ja-Latn-fonipa-hepburn-heploc").expect("Failed to canonicalise.");
    /// let all = registry.list_final().iter().count();
    /// assert_eq!(
    ///     all, 2,
    ///     "Supposed to be 2 entries: en-ZA and ja-Latn-alalc97-fonipa."
    /// );
    /// ```
    pub fn new_with_canonicaliser_with_underscore(
        canonicaliser: &RefCount<LocaleCanonicalizer>,
        underscore: bool,
    ) -> Self {
        Self {
            normalised: MutCell::new(HashMap::new()),
            reverse_normalised: MutCell::new(HashMap::new()),
            canonicalised: MutCell::new(HashMap::new()),
            reverse_canonicalised: MutCell::new(HashMap::new()),
            icu: MutCell::new(HashMap::new()),
            underscore,
            canonicaliser: RefCount::clone(canonicaliser),
        }
    }

    /// Obtain a referenced counted language tag [`Rc`]`<`[`String`]`>` or
    /// [`Arc`]`<String>` (when enabling with `sync` Cargo feature).
    ///
    /// Returns an error when the querying tag is malformed, that is, it does not
    /// conform to the [BCP 47 Language Tag] specification for being
    /// __well-formed__.
    ///
    /// No canonicalising of the language tag is done.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::rc::Rc;
    /// use i18n_core::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    /// let tag = registry.normalise("en-za").expect("Failed to parse language tag.");
    /// let tags = registry.list_normalised().iter().count();
    ///
    /// assert_eq!(tag.as_str(), "en-ZA", "Did not parse en-za to en-ZA BCP 47 format.");
    /// assert_eq!(tags, 1, "Supposed to be 1 entries: en-ZA.")
    /// ```
    ///
    /// [`Rc`]: std::rc::Rc
    /// [`Arc`]: std::sync::Arc
    /// [BCP 47 Language Tag]: https://www.rfc-editor.org/rfc/bcp/bcp47.txt
    pub fn normalise(&self, tag: &str) -> Result<RefCount<String>, LanguageTagRegistryError> {
        self.validate(tag, false)
    }

    /// Obtain a list of the original query language tags that produce the
    /// specified normalised tag.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::rc::Rc;
    /// use i18n_core::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    /// let norm = registry.normalise("en-za")
    ///     .expect("Failed to parse language tag.");
    /// let orig = registry.reverse_normalise(&norm);
    /// assert_eq!(
    ///     norm.as_str(),
    ///     "en-ZA",
    ///     "Could not parse en-za to en-ZA BCP 47 format."
    /// );
    /// assert_eq!(
    ///     orig.first().unwrap().as_str(),
    ///     "en-za",
    ///     "Should be original en-za."
    /// );
    /// ```
    ///
    /// [`Rc`]: std::rc::Rc
    /// [`Arc`]: std::sync::Arc
    /// [BCP 47 Language Tag]: https://www.rfc-editor.org/rfc/bcp/bcp47.txt
    pub fn reverse_normalise(&self, tag: &RefCount<String>) -> Vec<RefCount<String>> {
        #[cfg(not(feature = "sync"))]
        match self.reverse_normalised.borrow().get(tag) {
            Some(value) => value.to_vec(),
            None => Vec::new(),
        }

        #[cfg(feature = "sync")]
        match self.reverse_normalised.lock().unwrap().get(tag) {
            Some(value) => value.to_vec(),
            None => Vec::new(),
        }
    }

    /// Obtain a referenced counted language tag [`Rc`]`<`[`String`]`>` or
    /// [`Arc`]`<String>` (when enabling with `sync` Cargo feature).
    ///
    /// Returns an error when the querying tag is malformed, that is, it does not
    /// conform to the [BCP 47 Language Tag] specification for being
    /// __well-formed__.
    ///
    /// Deprecated tags (containing deprecated subtag(s)) may still produce a valid
    /// BCP 47 Language Tag during the ICU4X locale canonicalising process of the
    /// querying tag. Thus, the registry stores both the querying tag and the
    /// resultant BCP 47 Language Tag.
    ///
    /// Note: Some BCP 47 canonicalization data is not part of the CLDR json
    /// package.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::rc::Rc;
    /// use i18n_core::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    /// let result = registry.canonicalise( "ja-Latn-fonipa-hepburn-heploc" )
    ///     .expect( "Failed to parse language tag." );
    ///
    /// assert_eq!( result.as_str(), "ja-Latn-alalc97-fonipa", "Did not parse ja-Latn-fonipa-hepburn-heploc to ja-Latn-alalc97-fonipa BCP 47 format." );
    /// ```
    ///
    /// [`Rc`]: std::rc::Rc
    /// [`Arc`]: std::sync::Arc
    /// [BCP 47 Language Tag]: https://www.rfc-editor.org/rfc/bcp/bcp47.txt
    pub fn canonicalise(&self, tag: &str) -> Result<RefCount<String>, LanguageTagRegistryError> {
        self.validate(tag, true)
    }

    /// Obtain a list of the original query language tags that produce the
    /// specified canonicalised tag.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::rc::Rc;
    /// use i18n_core::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    /// let canon = registry.canonicalise("ja-Latn-fonipa-hepburn-heploc")
    ///     .expect("Failed to parse language tag.");
    /// let orig = registry.reverse_canoncalise(&canon);
    /// assert_eq!(
    ///     canon.as_str(),
    ///     "ja-Latn-alalc97-fonipa",
    ///     "Could not parse ja-Latn-fonipa-hepburn-heploc to \
    ///         ja-Latn-alalc97-fonipa BCP 47 format."
    /// );
    /// assert_eq!(
    ///     orig.first().unwrap().as_str(),
    ///     "ja-Latn-fonipa-hepburn-heploc",
    ///     "Should be original ja-Latn-fonipa-hepburn-heploc."
    /// );
    /// ```
    pub fn reverse_canoncalise(&self, tag: &RefCount<String>) -> Vec<RefCount<String>> {
        let mut list = Vec::new();

        #[cfg(not(feature = "sync"))]
        if let Some(value) = self.reverse_canonicalised.borrow().get(tag) {
            for norm in value.iter() {
                for orig in self.reverse_normalised.borrow().get(norm).unwrap().iter() {
                    list.push(RefCount::clone(orig));
                }
            }
        }

        #[cfg(feature = "sync")]
        if let Some(value) = self.reverse_canonicalised.lock().unwrap().get(tag) {
            for norm in value.iter() {
                for orig in self
                    .reverse_normalised
                    .lock()
                    .unwrap()
                    .get(norm)
                    .unwrap()
                    .iter()
                {
                    list.push(RefCount::clone(orig));
                }
            }
        }

        if list.is_empty() {
            #[cfg(not(feature = "sync"))]
            if let Some(value) = self.reverse_normalised.borrow().get(tag) {
                for orig in value {
                    list.push(RefCount::clone(orig));
                }
            }

            #[cfg(feature = "sync")]
            if let Some(value) = self.reverse_normalised.lock().unwrap().get(tag) {
                for orig in value {
                    list.push(RefCount::clone(orig));
                }
            }
        }
        list
    }

    /// Obtain a reference counted [`Rc`] or [`Arc`] (using feature `sync`) ICU4X
    /// [`LanguageIdentifier`] or [`Locale`] (using feature `icu_locale_extend`)
    /// instances from the internal ICU4X cache.
    ///
    /// # Examples
    ///
    /// ```
    /// use icu_locale::Locale;
    /// use std::rc::Rc;
    /// use i18n_core::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    /// let tag = registry.normalise("en-za").expect("Failed to parse language tag.");
    /// let locale = registry.icu_language(&tag).expect("Failed to parse language tag.");
    /// assert_eq!(locale.to_string(), "en-ZA", "Did not parse en-za.");
    /// ```
    ///
    /// [`Rc`]: std::rc::Rc
    /// [`Arc`]: std::sync::Arc
    /// [`LanguageIdentifier`]: icu_locale::LanguageIdentifier
    /// [`Locale`]: icu_locale::Locale
    pub fn icu_language(
        &self,
        tag: &RefCount<String>,
    ) -> Result<RefCount<IcuLanguage>, LanguageTagRegistryError> {
        #[cfg(not(feature = "sync"))]
        if let Some(result) = self.icu.borrow().get(tag) {
            return Ok(RefCount::clone(result));
        }

        #[cfg(feature = "sync")]
        if let Some(result) = self.icu.lock().unwrap().get(tag) {
            return Ok(RefCount::clone(result));
        }

        let icu_language = RefCount::new(IcuLanguage::try_from_str(tag.as_str())?);

        #[cfg(not(feature = "sync"))]
        self.icu
            .borrow_mut()
            .insert(RefCount::clone(tag), RefCount::clone(&icu_language));

        #[cfg(feature = "sync")]
        self.icu
            .lock()
            .unwrap()
            .insert(RefCount::clone(tag), RefCount::clone(&icu_language));

        Ok(icu_language)
    }

    /// Obtain a list of all the original querying language tags from the
    /// `LanguageTagRegistry`.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::rc::Rc;
    /// use i18n_core::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    /// registry.normalise("en-za").expect("Failed to parse language tag.");
    /// let count = registry.list_original().iter().count();
    /// assert_eq!(count, 1, "Supposed to be 1 entries: en-za.");
    /// ```
    pub fn list_original(&self) -> Vec<RefCount<String>> {
        #[cfg(not(feature = "sync"))]
        {
            self.normalised
                .borrow()
                .keys()
                .map(RefCount::clone)
                .collect()
        }

        #[cfg(feature = "sync")]
        {
            self.normalised
                .lock()
                .unwrap()
                .keys()
                .map(RefCount::clone)
                .collect()
        }
    }

    /// Obtain a list of all the normalised language tags from the
    /// `LanguageTagRegistry`.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::rc::Rc;
    /// use i18n_core::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    /// registry.normalise("en-ZA").expect("Failed to parse language tag.");
    /// let count = registry.list_normalised().iter().count();
    /// assert_eq!(count, 1, "Supposed to be 1 entries: en-ZA.");
    /// ```
    pub fn list_normalised(&self) -> Vec<RefCount<String>> {
        let mut list = Vec::new();

        #[cfg(not(feature = "sync"))]
        {
            for norm in self.normalised.borrow().values() {
                if !list.contains(norm) {
                    list.push(RefCount::clone(norm));
                }
            }
        }

        #[cfg(feature = "sync")]
        {
            for norm in self.normalised.lock().unwrap().values() {
                if !list.contains(norm) {
                    list.push(RefCount::clone(norm));
                }
            }
        }

        list
    }

    /// Obtain a list of all the canonicalised language tags from the
    /// `LanguageTagRegistry`.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::rc::Rc;
    /// use i18n_core::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    /// registry.canonicalise("ja-Latn-fonipa-hepburn-heploc").expect("Failed to canonicalise.");
    /// let count = registry.list_canoicalised().iter().count();
    /// assert_eq!(
    ///     count, 1,
    ///     "There should be 1 canicalised tag (ja-Latn-fonipa-hepburn-heploc)"
    /// );
    /// ```
    pub fn list_canoicalised(&self) -> Vec<RefCount<String>> {
        let mut list = Vec::new();

        #[cfg(not(feature = "sync"))]
        {
            for norm in self.canonicalised.borrow().values() {
                if !list.contains(norm) {
                    list.push(RefCount::clone(norm));
                }
            }
        }

        #[cfg(feature = "sync")]
        {
            for norm in self.canonicalised.lock().unwrap().values() {
                if !list.contains(norm) {
                    list.push(RefCount::clone(norm));
                }
            }
        }

        list
    }

    /// Obtain a list of all the normalised and canonicalised language tags from
    /// the `LanguageTagRegistry`.
    ///
    /// # Examples
    ///
    /// ```
    /// use i18n_core::LanguageTagRegistryPreferences;
    /// use std::rc::Rc;
    /// use i18n_core::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::new_with_preferences(
    ///     LanguageTagRegistryPreferences {
    ///         underscore: Some(true),
    ///         canonicaliser: None,
    ///     }
    /// );
    /// registry.normalise("en_za").expect("Failed to parse language tag.");
    /// registry.canonicalise("ja-Latn-fonipa-hepburn-heploc").expect("Failed to canonicalise.");
    /// let all = registry.list_final().iter().count();
    /// assert_eq!(
    ///     all, 2,
    ///     "Supposed to be 2 entries: en-ZA and ja-Latn-alalc97-fonipa."
    /// );
    /// ```
    pub fn list_final(&self) -> Vec<RefCount<String>> {
        let mut list = self.list_canoicalised();

        #[cfg(not(feature = "sync"))]
        {
            for norm in self.canonicalised.borrow().values() {
                if !list.contains(norm) {
                    list.push(RefCount::clone(norm));
                }
            }
        }

        #[cfg(feature = "sync")]
        {
            for norm in self.canonicalised.lock().unwrap().values() {
                if !list.contains(norm) {
                    list.push(RefCount::clone(norm));
                }
            }
        }

        // Add languages that was not canonicalised.

        #[cfg(not(feature = "sync"))]
        {
            let canonicalised = self.canonicalised.borrow();
            for norm in self.normalised.borrow().values() {
                if !canonicalised.contains_key(norm) {
                    list.push(RefCount::clone(norm));
                }
            }
        }

        #[cfg(feature = "sync")]
        {
            let canonicalised = self.canonicalised.lock().unwrap();
            for norm in self.normalised.lock().unwrap().values() {
                if !canonicalised.contains_key(norm) {
                    list.push(RefCount::clone(norm));
                }
            }
        }

        list
    }

    /// Obtain a list of all the language tags from the
    /// `LanguageTagRegistry` that requested `ICU4X`
    /// [`LanguageIdentifier`] or [`Locale`] (using the feature `icu_locale_extend`)
    /// instances.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::rc::Rc;
    /// use i18n_core::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    /// let norm = registry.normalise("en-ZA").expect("Failed to parse language tag.");
    /// registry.icu_language(&norm).expect("Failed to parse language tag.");
    /// let count = registry.list_icu_language().iter().count();
    /// assert_eq!(count, 1, "Supposed to be 1 entries: en-ZA.");
    /// ```
    pub fn list_icu_language(&self) -> Vec<RefCount<String>> {
        #[cfg(not(feature = "sync"))]
        {
            self.icu.borrow().keys().map(RefCount::clone).collect()
        }

        #[cfg(feature = "sync")]
        {
            self.icu
                .lock()
                .unwrap()
                .keys()
                .map(RefCount::clone)
                .collect()
        }
    }

    /// Obtain the locale canonicaliser of the `LanguageTagRegistry`.
    pub fn locale_canonicaliser(&self) -> &RefCount<LocaleCanonicalizer> {
        &self.canonicaliser
    }

    /// Obtain if the `LanguageTagRegistry` supports underscore (`_`) to hyphen
    /// (`-`) conversions.
    pub fn is_underscore(&self) -> bool {
        self.underscore
    }

    //
    // ----- Internal functions
    //

    fn validate(
        &self,
        tag: &str,
        canonicalise: bool,
    ) -> Result<RefCount<String>, LanguageTagRegistryError> {
        let mut orig = tag.to_string();
        orig.shrink_to_fit();
        let rc_orig = RefCount::new(orig);

        // Check if requested tag is already in normalised or canonicalsed.
        #[cfg(not(feature = "sync"))]
        if let Some(found) = self.normalised.borrow().get(&rc_orig) {
            if canonicalise && let Some(found2) = self.canonicalised.borrow().get(found) {
                return Ok(RefCount::clone(found2));
            }
            return Ok(RefCount::clone(found));
        }

        #[cfg(feature = "sync")]
        if let Some(found) = self.normalised.lock().unwrap().get(&rc_orig) {
            if canonicalise && let Some(found2) = self.canonicalised.lock().unwrap().get(found) {
                return Ok(RefCount::clone(found2));
            }
            return Ok(RefCount::clone(found));
        }

        // Requested tag is not in normalised.
        let mut converted = if self.underscore {
            // Change _ to -
            tag.replace('_', "-")
        } else {
            tag.to_string()
        };
        converted.shrink_to_fit();
        let icu_language = IcuLanguage::try_from_str(&converted)?;
        let mut norm = icu_language.to_string();
        norm.shrink_to_fit();
        let rc_norm = RefCount::new(norm);

        #[cfg(not(feature = "sync"))]
        self.normalised
            .borrow_mut()
            .insert(RefCount::clone(&rc_orig), RefCount::clone(&rc_norm));

        #[cfg(feature = "sync")]
        self.normalised
            .lock()
            .unwrap()
            .insert(RefCount::clone(&rc_orig), RefCount::clone(&rc_norm));

        #[cfg(not(feature = "sync"))]
        if let Some(list) = self.reverse_normalised.borrow_mut().get_mut(&rc_norm) {
            list.push(RefCount::clone(&rc_orig));
        } else {
            self.reverse_normalised
                .borrow_mut()
                .insert(RefCount::clone(&rc_norm), vec![RefCount::clone(&rc_orig)]);
        }

        #[cfg(feature = "sync")]
        if let Some(list) = self.reverse_normalised.lock().unwrap().get_mut(&rc_norm) {
            list.push(RefCount::clone(&rc_orig));
        } else {
            self.reverse_normalised
                .lock()
                .unwrap()
                .insert(RefCount::clone(&rc_norm), vec![RefCount::clone(&rc_orig)]);
        }

        if canonicalise {
            #[cfg(not(feature = "icu_locale_extend"))]
            let mut locale: Locale = icu_language.into();

            #[cfg(feature = "icu_locale_extend")]
            let mut locale = icu_language;

            #[cfg(not(feature = "sync"))]
            if !self.canonicalised.borrow().contains_key(&rc_norm) {
                match self.canonicaliser.canonicalize(&mut locale) {
                    TransformResult::Modified => {
                        let mut canon = locale.to_string();
                        canon.shrink_to_fit();
                        let rc_canon = RefCount::new(canon);
                        self.canonicalised
                            .borrow_mut()
                            .insert(RefCount::clone(&rc_norm), RefCount::clone(&rc_canon));
                        if let Some(list) =
                            self.reverse_canonicalised.borrow_mut().get_mut(&rc_canon)
                        {
                            list.push(RefCount::clone(&rc_norm));
                        } else {
                            self.reverse_canonicalised.borrow_mut().insert(
                                RefCount::clone(&rc_canon),
                                vec![RefCount::clone(&rc_norm)],
                            );
                        }
                        return Ok(RefCount::clone(&rc_canon));
                    }
                    TransformResult::Unmodified => {}
                }
            }

            #[cfg(feature = "sync")]
            if !self.canonicalised.lock().unwrap().contains_key(&rc_norm) {
                match self.canonicaliser.canonicalize(&mut locale) {
                    TransformResult::Modified => {
                        let mut canon = locale.to_string();
                        canon.shrink_to_fit();
                        let rc_canon = RefCount::new(canon);
                        self.canonicalised
                            .lock()
                            .unwrap()
                            .insert(RefCount::clone(&rc_norm), RefCount::clone(&rc_canon));
                        if let Some(list) = self
                            .reverse_canonicalised
                            .lock()
                            .unwrap()
                            .get_mut(&rc_canon)
                        {
                            list.push(RefCount::clone(&rc_norm));
                        } else {
                            self.reverse_canonicalised.lock().unwrap().insert(
                                RefCount::clone(&rc_canon),
                                vec![RefCount::clone(&rc_norm)],
                            );
                        }

                        return Ok(RefCount::clone(&rc_canon));
                    }
                    TransformResult::Unmodified => {}
                }
            }
        }

        Ok(RefCount::clone(&rc_norm))
    }
}

#[cfg(feature = "icu_compiled_data")]
impl Default for LanguageTagRegistry {
    /// Alias to `LanguageTagRegistry::new()`.
    fn default() -> Self {
        Self::new()
    }
}

/// The preferences to use in creating the `LanguageTagRegistry` instance when
/// using the constructor `LanguageTagRegistry::new_with_preferences()`.
#[derive(Debug, Default)]
pub struct LanguageTagRegistryPreferences {
    /// When `underscore` is set to `Some(true)`, all underscores (`_`) are
    /// converted to hyphens (`-`).
    ///
    /// `None` or `Some(false)`: No conversion occurs, resulting in parsing errors
    /// within ICU4X.
    pub underscore: Option<bool>,

    /// Use to provide a specific `LocaleCanonicalizer` for the
    /// `LanguageTagRegistry`.
    ///
    /// `None`: The `LanguageTagRegistry` will use a `LocaleCanonicalizer` that
    /// uses compiled data.
    pub canonicaliser: Option<RefCount<LocaleCanonicalizer>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[cfg(feature = "icu_compiled_data")]
    #[test]
    fn normalise() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        let tag = registry.normalise("en-za")?;
        assert_eq!(
            tag.as_str(),
            "en-ZA",
            "Could not parse en-za to en-ZA BCP 47 format."
        );
        Ok(())
    }

    #[cfg(feature = "icu_compiled_data")]
    #[test]
    fn reverse_normalise() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        let norm = registry.normalise("en-za")?;
        let orig = registry.reverse_normalise(&norm);
        assert_eq!(
            norm.as_str(),
            "en-ZA",
            "Could not parse en-za to en-ZA BCP 47 format."
        );
        assert_eq!(
            orig.first().unwrap().as_str(),
            "en-za",
            "Should be original en-za."
        );
        Ok(())
    }

    #[cfg(feature = "icu_compiled_data")]
    #[test]
    fn canonicalise() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        let tag = registry.canonicalise("ja-Latn-fonipa-hepburn-heploc")?;
        assert_eq!(
            tag.as_str(),
            "ja-Latn-alalc97-fonipa",
            "Could not parse ja-Latn-fonipa-hepburn-heploc to ja-Latn-alalc97-fonipa BCP 47 format."
        );
        Ok(())
    }

    #[cfg(feature = "icu_compiled_data")]
    #[test]
    fn reverse_canonicalise() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        let canon = registry.canonicalise("ja-Latn-fonipa-hepburn-heploc")?;
        let orig = registry.reverse_canoncalise(&canon);
        assert_eq!(
            canon.as_str(),
            "ja-Latn-alalc97-fonipa",
            "Could not parse ja-Latn-fonipa-hepburn-heploc to ja-Latn-alalc97-fonipa BCP 47 format."
        );
        assert_eq!(
            orig.first().unwrap().as_str(),
            "ja-Latn-fonipa-hepburn-heploc",
            "Should be original ja-Latn-fonipa-hepburn-heploc."
        );
        Ok(())
    }

    #[cfg(feature = "icu_compiled_data")]
    #[test]
    fn invalid_separator() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        let tag = registry.normalise("en_ZA");
        match tag {
            Ok(_) => assert!(false, "Underscore separator must not produce valid tag."),
            Err(_) => assert!(true, "Underscore resulted in ParserError."),
        }
        Ok(())
    }

    #[cfg(feature = "icu_compiled_data")]
    #[test]
    fn icu_language() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        let tag = registry.normalise("en-ZA")?;
        let locale = registry.icu_language(&tag)?;
        assert_eq!(locale.to_string(), "en-ZA", "Did not parse en-ZA.");
        Ok(())
    }

    #[cfg(feature = "icu_compiled_data")]
    #[test]
    fn list_original() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        registry.normalise("en-za")?;
        let count = registry.list_original().iter().count();
        assert_eq!(count, 1, "Supposed to be 1 entries: en-za.");
        Ok(())
    }

    #[cfg(feature = "icu_compiled_data")]
    #[test]
    fn list_normalised() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        registry.normalise("en-ZA")?;
        let count = registry.list_normalised().iter().count();
        assert_eq!(count, 1, "Supposed to be 1 entries: en-ZA.");
        Ok(())
    }

    #[cfg(feature = "icu_compiled_data")]
    #[test]
    fn list_final() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::new_with_preferences(LanguageTagRegistryPreferences {
            underscore: Some(true),
            canonicaliser: None,
        });
        registry.normalise("en_za")?;
        registry.canonicalise("ja-Latn-fonipa-hepburn-heploc")?;
        let all = registry.list_final().iter().count();
        assert_eq!(
            all, 2,
            "Supposed to be 2 entries: en-ZA and ja-Latn-alalc97-fonipa."
        );
        Ok(())
    }

    #[cfg(feature = "icu_compiled_data")]
    #[test]
    fn list_canoicalised() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        registry.canonicalise("ja-Latn-fonipa-hepburn-heploc")?;
        let count = registry.list_canoicalised().iter().count();
        assert_eq!(
            count, 1,
            "There should be 1 canicalised tag (ja-Latn-fonipa-hepburn-heploc)"
        );
        Ok(())
    }

    #[cfg(feature = "icu_compiled_data")]
    #[test]
    fn list_icu_language() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        let norm = registry.normalise("en-ZA")?;
        registry.icu_language(&norm)?;
        let count = registry.list_icu_language().iter().count();
        assert_eq!(count, 1, "Supposed to be 1 entries: en-ZA.");
        Ok(())
    }

    #[cfg(feature = "icu_compiled_data")]
    #[test]
    fn underscore_convert() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::new_with_preferences(LanguageTagRegistryPreferences {
            underscore: Some(true),
            canonicaliser: None,
        });
        registry.normalise("en_za")?;
        let count = registry.list_normalised().iter().count();
        assert_eq!(count, 1, "Supposed to be 1 entries: en_ZA.");
        Ok(())
    }

    #[cfg(feature = "icu_compiled_data")]
    #[test]
    fn invalid_tag() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        match registry.normalise("hnfg-lku") {
            Ok(_) => panic!("Must fail as tag is invalid."),
            Err(_) => Ok(()),
        }
    }

    #[test]
    fn test_icu_locale_tag() -> Result<(), Box<dyn Error>> {
        let tag = icu_locale::Locale::try_from_str("en-za")?.to_string();
        assert_eq!(tag.as_str(), "en-ZA", "Supposed to change to: en-ZA.");
        Ok(())
    }

    #[test]
    fn test_icu_normalize_tag() -> Result<(), Box<dyn Error>> {
        let tag = icu_locale::Locale::normalize("en-us")?.to_string();
        assert_eq!(tag.as_str(), "en-US", "Supposed to change to: en-US.");
        Ok(())
    }
}
