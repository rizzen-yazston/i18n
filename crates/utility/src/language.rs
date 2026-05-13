// This file is part of `i18n_utility-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_utility-rizzen-yazston` crate.

#![allow(unexpected_cfgs)]

use crate::LanguageTagRegistryError;

#[cfg(not(feature = "extend"))]
use icu_locale::LanguageIdentifier as IcuLanguage;

#[cfg(feature = "extend")]
use icu_locale::Locale as IcuLanguage;

use icu_locale::{Locale, LocaleCanonicalizer};

#[cfg(not(feature = "sync"))]
use std::cell::RefCell as MutCell;

#[cfg(not(feature = "sync"))]
use std::rc::Rc as RefCount;

#[cfg(feature = "sync")]
#[cfg(target_has_atomic = "ptr")]
use std::sync::{Arc as RefCount, Mutex as MutCell};

use std::collections::HashMap;
use std::iter::FromIterator;

#[cfg(doc)]
use icu_locale::LanguageIdentifier;

#[cfg(doc)]
use std::sync::{Arc, Mutex};

#[cfg(doc)]
use std::rc::Rc;

#[cfg(doc)]
use std::cell::RefCell;

/// An immutable normalised [BCP 47 Language Tag] string, that is the result of
/// using [`LanguageTagRegistry::tag()`], or a canonicalised result when using
/// [`LanguageTagRegistry::canonicalised_tag()`].
///
/// This struct holds the result of the [`LanguageIdentifier::normalize()`]
/// method.
///
/// If the cargo feature `icu_extended` is enabled, the `LanguageTag` instance
/// will use the [`Locale::normalize()`] method.
///
/// Currently, the `normalize()` method (internally the `try_from_bytes()`
/// method) only checks that the language tag is __well-formed__. In the future,
/// the method will also perform the __valid__ and __canonical__ checks.
///
/// [BCP 47 Language Tag]: https://www.rfc-editor.org/rfc/bcp/bcp47.txt
/// [`LanguageIdentifier::normalize()`]:
/// icu_locale::LanguageIdentifier::normalize()
/// [`Locale::normalize()`]: icu_locale::Locale::normalize()
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LanguageTag {
    tag: String,
}

impl LanguageTag {
    /// Obtain a reference [`&str`] to the internal string.
    pub fn as_str(&self) -> &str {
        self.tag.as_str()
    }
}

/// Registry for holding the validated [BCP 47 Language Tag] strings, and
/// optionally holding the `ICU4X` [`LanguageIdentifier`] or [`Locale`] (using
/// feature `icu_extended`) instances.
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
/// convert the underscore to hyphen (`-`) when using
/// `LanguageTagRegistry::new(true)`.
///
/// # Examples
///
/// ```
/// use icu_locale::Locale;
/// use std::rc::Rc;
/// use i18n_utility::LanguageTagRegistry;
///
/// let registry = LanguageTagRegistry::default();
/// let result = registry.tag( "en-ZA" ).expect( "Failed to parse language tag." );
/// let tags = registry.list().iter().count();
///
/// assert_eq!( result.as_str(), "en-ZA", "Did not parse en-ZA to en-ZA BCP 47 format." );
/// assert_eq!( tags, 1, "Supposed to be 1 entries: en-ZA." )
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
    // Well-formed [BCP 47 Language Tag] strings.
    tags: MutCell<HashMap<String, RefCount<LanguageTag>>>,

    // Well-formed strings, but older ICU language identifiers with deprecated
    // subtag(s), and/or incorrect case used for subtag(s).
    deprecated: MutCell<HashMap<String, RefCount<LanguageTag>>>,

    // The cache of `LanguageIdentifier` or `Locale` instances.
    icu: MutCell<HashMap<RefCount<LanguageTag>, RefCount<IcuLanguage>>>,

    // Indicates whether the underscore is to be supported.
    // true indicates the underscore to be converted to hyphen prior to calling
    // ICU4X locale parsers.
    underscore: bool,

    // The locale canonicaliser.
    canonicaliser: LocaleCanonicalizer,
}

impl LanguageTagRegistry {
    pub fn new(underscore: bool) -> Self {
        #[cfg(not(feature = "extend"))]
        let canonicaliser = LocaleCanonicalizer::new_common();

        #[cfg(feature = "extend")]
        let canonicaliser = LocaleCanonicalizer::new_extended();

        LanguageTagRegistry {
            tags: MutCell::new(HashMap::<String, RefCount<LanguageTag>>::new()),
            deprecated: MutCell::new(HashMap::<String, RefCount<LanguageTag>>::new()),
            icu: MutCell::new(HashMap::<RefCount<LanguageTag>, RefCount<IcuLanguage>>::new()),
            underscore,
            canonicaliser,
        }
    }

    /// Obtain a referenced counted language tag [`Rc`]`<`[`LanguageTag`]`>` or
    /// [`Arc`]`<LanguageTag>` (using feature `sync`).
    ///
    /// Returns an error when the querying tag is malformed, that is, it does not
    /// conform to the [BCP 47 Language Tag] specification for being
    /// __Well-formed__.
    ///
    /// No canonicalising of the language tag is done.
    ///
    /// # Examples
    ///
    /// ```
    /// use icu_locale::Locale;
    /// use std::rc::Rc;
    /// use i18n_utility::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    /// let tag = registry.tag( "en-ZA" ).expect( "Failed to parse language tag." );
    /// let tags = registry.list().iter().count();
    ///
    /// assert_eq!( tag.as_str(), "en-ZA", "Did not parse en-ZA to en-ZA BCP 47 format." );
    /// assert_eq!( tags, 1, "Supposed to be 1 entries: en-ZA." )
    /// ```
    ///
    /// [`Rc`]: std::rc::Rc
    /// [`Arc`]: std::sync::Arc
    /// [BCP 47 Language Tag]: https://www.rfc-editor.org/rfc/bcp/bcp47.txt
    pub fn tag(
        &self,
        language_tag: &str,
    ) -> Result<RefCount<LanguageTag>, LanguageTagRegistryError> {
        self.process(language_tag, false)
    }

    /// Obtain a referenced counted language tag [`Rc`]`<`[`LanguageTag`]`>` or
    /// [`Arc`]`<LanguageTag>` (using feature `sync`).
    ///
    /// Returns an error when the querying tag is malformed, that is, it does not
    /// conform to the [BCP 47 Language Tag] specification for being
    /// __Well-formed__.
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
    /// use icu_locale::Locale;
    /// use std::rc::Rc;
    /// use i18n_utility::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    /// let result = registry.canonicalised_tag( "ja-Latn-fonipa-hepburn-heploc" ).expect( "Failed to parse language tag." );
    ///
    /// assert_eq!( result.as_str(), "ja-Latn-alalc97-fonipa", "Did not parse ja-Latn-fonipa-hepburn-heploc to ja-Latn-alalc97-fonipa BCP 47 format." );
    /// ```
    ///
    /// [`Rc`]: std::rc::Rc
    /// [`Arc`]: std::sync::Arc
    /// [BCP 47 Language Tag]: https://www.rfc-editor.org/rfc/bcp/bcp47.txt
    pub fn canonicalised_tag(
        &self,
        language_tag: &str,
    ) -> Result<RefCount<LanguageTag>, LanguageTagRegistryError> {
        self.process(language_tag, true)
    }

    /// Obtain a reference counted [`Rc`] or [`Arc`] (using feature `sync`) ICU4X
    /// [`LanguageIdentifier`] or [`Locale`] (using feature `icu_extended`)
    /// instances from the internal ICU4X cache.
    ///
    /// # Examples
    ///
    /// ```
    /// use icu_locale::Locale;
    /// use std::rc::Rc;
    /// use i18n_utility::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    /// let tag = registry.tag( "en-ZA" ).expect( "Failed to parse language tag." );
    /// let locale = registry.icu_language(&tag);
    ///
    /// assert_eq!(locale.to_string(), "en-ZA", "Did not parse en-ZA to en-ZA BCP 47 format.");
    /// ```
    ///
    /// [`Rc`]: std::rc::Rc
    /// [`Arc`]: std::sync::Arc
    /// [`LanguageIdentifier`]: icu_locale::LanguageIdentifier
    /// [`Locale`]: icu_locale::Locale
    pub fn icu_language(&self, language_tag: &RefCount<LanguageTag>) -> RefCount<IcuLanguage> {
        #[cfg(not(feature = "sync"))]
        if let Some(result) = self.icu.borrow().get(language_tag) {
            return RefCount::clone(result);
        }

        #[cfg(feature = "sync")]
        if let Some(result) = self.icu.lock().unwrap().get(language_tag) {
            return RefCount::clone(result);
        }

        let icu_language = RefCount::new(IcuLanguage::try_from_str(language_tag.as_str()).unwrap());

        #[cfg(not(feature = "sync"))]
        self.icu.borrow_mut().insert(
            RefCount::clone(language_tag),
            RefCount::clone(&icu_language),
        );

        #[cfg(feature = "sync")]
        self.icu.lock().unwrap().insert(
            RefCount::clone(language_tag),
            RefCount::clone(&icu_language),
        );

        icu_language
    }

    /// Returns a vector list of all the registered language tags of the
    /// [BCP 47 Language Tag] specification.
    ///
    /// # Examples
    ///
    /// ```
    /// use icu_locale::Locale;
    /// use std::rc::Rc;
    /// use i18n_utility::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    ///
    /// let result = registry.canonicalised_tag( "ja-Latn-fonipa-hepburn-heploc" ).expect( "Failed to parse language tag." );
    ///
    /// let tags = registry.list().iter().count();
    ///
    /// assert_eq!( result.as_str(), "ja-Latn-alalc97-fonipa", "Did not parse ja-Latn-fonipa-hepburn-heploc to ja-Latn-alalc97-fonipa BCP 47 format." );
    /// assert_eq!( tags, 1, "Supposed to be 1 entries: ja-Latn-alalc97-fonipa." )
    /// ```
    ///
    /// [BCP 47 Language Tag]: https://www.rfc-editor.org/rfc/bcp/bcp47.txt
    pub fn list(&self) -> Vec<RefCount<LanguageTag>> {
        #[cfg(not(feature = "sync"))]
        return Vec::from_iter(self.tags.borrow().values().map(RefCount::clone));

        #[cfg(feature = "sync")]
        Vec::from_iter(self.tags.lock().unwrap().values().map(RefCount::clone))
    }

    /// Returns a vector list of all the registered language tags of deprecated
    /// specification.
    ///
    /// # Examples
    ///
    /// ```
    /// use icu_locale::Locale;
    /// use std::rc::Rc;
    /// use i18n_utility::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    ///
    /// // Just adding deprecated tag.
    /// let result = registry.canonicalised_tag( "ja-Latn-fonipa-hepburn-heploc" ).expect( "Failed to parse language tag." );
    /// let deprecated_tags = registry.list_deprecated().iter().count();
    ///
    /// assert_eq!( result.as_str(), "ja-Latn-alalc97-fonipa", "Did not parse ja-Latn-fonipa-hepburn-heploc to ja-Latn-alalc97-fonipa BCP 47 format." );
    /// assert_eq!( deprecated_tags, 1, "Supposed to be 1 entries." )
    /// ```
    pub fn list_deprecated(&self) -> Vec<RefCount<LanguageTag>> {
        #[cfg(not(feature = "sync"))]
        return Vec::from_iter(self.deprecated.borrow().values().map(RefCount::clone));

        #[cfg(feature = "sync")]
        Vec::from_iter(
            self.deprecated
                .lock()
                .unwrap()
                .values()
                .map(RefCount::clone),
        )
    }

    /// Returns a vector list of all the registered language tags.
    ///
    /// Note: Each language tag included in the list can either be conforming
    /// [BCP 47 Language Tag] specification or deprecated specification.
    ///
    /// # Examples
    ///
    /// ```
    /// use icu_locale::Locale;
    /// use std::rc::Rc;
    /// use i18n_utility::LanguageTagRegistry;
    ///
    /// let registry = LanguageTagRegistry::default();
    ///
    /// // Just adding deprecated tag.
    /// let result = registry.canonicalised_tag( "ja-Latn-fonipa-hepburn-heploc" ).expect( "Failed to parse language tag." );
    ///  let all_tags = registry.list_all().iter().count();
    ///
    /// assert_eq!( result.as_str(), "ja-Latn-alalc97-fonipa", "Did not parse ja-Latn-fonipa-hepburn-heploc to ja-Latn-alalc97-fonipa BCP 47 format." );
    /// assert_eq!( all_tags, 2, "Supposed to be 2 entries: ja-Latn-fonipa-hepburn-heploc, ja-Latn-alalc97-fonipa." )
    /// ```
    ///
    /// [BCP 47 Language Tag]: https://www.rfc-editor.org/rfc/bcp/bcp47.txt
    pub fn list_all(&self) -> Vec<RefCount<LanguageTag>> {
        #[cfg(not(feature = "sync"))]
        let mut list = Vec::from_iter(self.tags.borrow().values().map(RefCount::clone));

        #[cfg(feature = "sync")]
        let mut list = Vec::from_iter(self.tags.lock().unwrap().values().map(RefCount::clone));

        #[cfg(not(feature = "sync"))]
        let mut deprecated = Vec::from_iter(self.deprecated.borrow().values().map(RefCount::clone));

        #[cfg(feature = "sync")]
        let mut deprecated = Vec::from_iter(
            self.deprecated
                .lock()
                .unwrap()
                .values()
                .map(RefCount::clone),
        );

        list.append(&mut deprecated);
        list
    }

    //
    // ----- Internal functions
    //

    // Does the actual processing of the string.
    fn process(
        &self,
        language_tag: &str,
        canonicalise: bool,
    ) -> Result<RefCount<LanguageTag>, LanguageTagRegistryError> {
        // Check if requested tag is already in tags.
        #[cfg(not(feature = "sync"))]
        if let Some(result) = self.tags.borrow().get(language_tag) {
            return Ok(RefCount::clone(result));
        }

        #[cfg(feature = "sync")]
        if let Some(result) = self.tags.lock().unwrap().get(language_tag) {
            return Ok(RefCount::clone(result));
        }

        // Check if requested tag is already in deprecated.
        #[cfg(not(feature = "sync"))]
        if let Some(result) = self.deprecated.borrow().get(language_tag) {
            return Ok(RefCount::clone(result));
        }

        #[cfg(feature = "sync")]
        if let Some(result) = self.deprecated.lock().unwrap().get(language_tag) {
            return Ok(RefCount::clone(result));
        }

        // Requested tag is not in registry, validate the supplied tag.
        let converted = if self.underscore {
            // Change _ to -
            language_tag.replace('_', "-")
        } else {
            language_tag.to_string()
        };
        //let normalised = ;
        let new_tag = if canonicalise {
            let mut locale = Locale::try_from_str(&converted)?;
            self.canonicaliser.canonicalize(&mut locale);
            locale.to_string()
        } else {
            IcuLanguage::normalize(&converted)?.to_string()
        };

        // Check if requested tag is just another deprecated tag of already registered
        // tag.
        {
            #[cfg(not(feature = "sync"))]
            if let Some(result) = self.tags.borrow().get(new_tag.as_str()) {
                self.deprecated
                    .borrow_mut()
                    .insert(language_tag.to_string(), RefCount::clone(result));
                return Ok(RefCount::clone(result));
            }

            #[cfg(feature = "sync")]
            if let Some(result) = self.tags.lock().unwrap().get(&new_tag) {
                self.deprecated
                    .lock()
                    .unwrap()
                    .insert(language_tag.to_string(), RefCount::clone(result));
                return Ok(RefCount::clone(result));
            }
        }

        // Requested tag is not in tags or deprecated, add to registry and return
        // reference counted tag.
        let rc_new_tag = RefCount::new(LanguageTag {
            tag: new_tag.to_string(),
        });
        if language_tag != rc_new_tag.as_str() {
            #[cfg(not(feature = "sync"))]
            self.deprecated
                .borrow_mut()
                .insert(language_tag.to_string(), RefCount::clone(&rc_new_tag));

            #[cfg(feature = "sync")]
            self.deprecated
                .lock()
                .unwrap()
                .insert(language_tag.to_string(), RefCount::clone(&rc_new_tag));
        }

        #[cfg(not(feature = "sync"))]
        self.tags.borrow_mut().insert(
            rc_new_tag.as_str().to_string(),
            RefCount::clone(&rc_new_tag),
        );

        #[cfg(feature = "sync")]
        self.tags.lock().unwrap().insert(
            rc_new_tag.as_str().to_string(),
            RefCount::clone(&rc_new_tag),
        );

        Ok(RefCount::clone(&rc_new_tag))
    }
}

impl Default for LanguageTagRegistry {
    /// Default does not support converting of underscore (`_`) to hyphen (`-`).
    fn default() -> Self {
        Self::new(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn tag() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        let tag = registry.tag("en-za")?;
        assert_eq!(
            tag.as_str(),
            "en-ZA",
            "Could not parse en-za to en-ZA BCP 47 format."
        );
        Ok(())
    }

    #[test]
    fn canonicalised_tag() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        let tag = registry.canonicalised_tag("ja-Latn-fonipa-hepburn-heploc")?;
        assert_eq!(
            tag.as_str(),
            "ja-Latn-alalc97-fonipa",
            "Could not parse ja-Latn-fonipa-hepburn-heploc to ja-Latn-alalc97-fonipa BCP 47 format."
        );
        Ok(())
    }

    #[test]
    fn invalid_separator() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        let tag = registry.tag("en_ZA");
        match tag {
            Ok(_) => assert!(false, "Underscore separator must not produce valid tag."),
            Err(_) => assert!(true, "Underscore resulted in ParserError."),
        }
        Ok(())
    }

    #[test]
    fn icu_language() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        let tag = registry.tag("en-ZA")?;
        let locale = registry.icu_language(&tag);
        assert_eq!(locale.to_string(), "en-ZA", "Did not parse en-ZA.");
        Ok(())
    }

    #[test]
    fn list() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        registry.tag("en-ZA")?;
        let pcb47 = registry.list().iter().count();
        assert_eq!(pcb47, 1, "Supposed to be 1 entries: en-ZA.");
        Ok(())
    }

    #[test]
    fn list_all() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::new(true);
        registry.tag("en_za")?;
        let all = registry.list_all().iter().count();
        assert_eq!(all, 2, "Supposed to be 2 entries: en_ZA and en-ZA.");
        Ok(())
    }

    #[test]
    fn list_deprecated() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        registry.canonicalised_tag("ja-Latn-fonipa-hepburn-heploc")?;
        let deprecated = registry.list_deprecated().iter().count();
        assert_eq!(
            deprecated, 1,
            "There should be 1 deprecated tag (ja-Latn-fonipa-hepburn-heploc)"
        );
        Ok(())
    }

    #[test]
    fn underscore_convert() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::new(true);
        registry.tag("en_za")?;
        let deprecated = registry.list_deprecated().iter().count();
        assert_eq!(deprecated, 1, "Supposed to be 1 entries: en_ZA.");
        Ok(())
    }

    #[test]
    fn invalid_tag() -> Result<(), Box<dyn Error>> {
        let registry = LanguageTagRegistry::default();
        match registry.tag("hnfg-lku") {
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
