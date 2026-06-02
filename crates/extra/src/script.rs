// This file is part of `i18n_extra-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_extra-rizzen-yazston` crate.

//! This module expands the ICU4X [`IcuDirection`] enum that only supports the
//! grapheme flow direction within a line of text.
//!
//! Simple enum types for text flow directions of various scripts. All
//! line-by-line written scripts are supported, that is, arranging text into
//! lines of words (most alphabets) or symbols (pictographic) with a specific
//! direction of the lines on a page of text, while the graphemes within the
//! line have a specific direction (or reversing direction on alternating lines
//! for boustrophedonically scripts).
//!
//! Contains compiled data for over 200 scripts listed in the ISO 15924.

#[cfg(doc)]
use icu_locale::Direction as IcuDirection;

use icu_locale::{LocaleExpander, TransformResult};
use std::collections::HashMap;

#[cfg(not(feature = "icu_locale_extend"))]
use icu_locale::LanguageIdentifier;

#[cfg(feature = "icu_locale_extend")]
use icu_locale::Locale;

/// The possible directions in which the graphemes or lines flow.
///
/// `Right` is the default, as in most languages, the graphemes flow from left
/// to right in the lines.
#[derive(Default, Debug, Clone, PartialEq)]
pub enum Direction {
    /// Lines or graphemes flows from right to left.
    Left,

    #[default]
    /// Lines or graphemes flows from left to right.
    ///
    /// Chosen as default as most scripts have lines flowing downwards (almost all
    /// applications' UIs) and graphemes flowing left to right (many applications'
    /// UIs).
    Right,

    /// Lines or graphemes flows from bottom to top.
    Up,

    /// Lines or graphemes flows from top to bottom.
    Down,
}

impl Direction {
    #[allow(dead_code)]
    /// Return the enum as a [`&str`].
    fn as_str(&self) -> &str {
        match self {
            Direction::Left => "Left",
            Direction::Right => "Right",
            Direction::Up => "Up",
            Direction::Down => "Down",
        }
    }
}

/// The possible directions in how the text flows for both vertical and
/// horizontal directions. The first direction is the flow of lines on a page,
/// while the second direction is the flow of graphemes in a line.
#[non_exhaustive]
#[derive(Default, Debug, Clone, PartialEq)]
pub enum ScriptDirection {
    /// The lines flow down with graphemes flow to the right.
    ///
    /// Chosen as default as most scripts have lines flowing downwards (almost all
    /// applications' UIs) and graphemes flowing left to right (many applications'
    /// UIs).
    #[default]
    DownRight,

    /// The lines flow down with graphemes flow to the left.
    DownLeft,

    /// The lines flow up with graphemes flow to the right.
    UpRight,

    /// The lines flow up with graphemes flow to the left.
    UpLeft,

    /// The lines flow to the right with graphemes flow down.
    RightDown,

    /// The lines flow to the right with graphemes flow up.
    RightUp,

    /// The lines flow to the left with graphemes flow down.
    LeftDown,

    /// The lines flow to the left with graphemes flow up.
    LeftUp,
}

impl ScriptDirection {
    /// Convert the `ScriptDirection` into a pair of [`Direction`] for lines and
    /// graphemes.
    pub fn directions(&self) -> (Direction, Direction) {
        match self {
            ScriptDirection::DownRight => (Direction::Down, Direction::Right),
            ScriptDirection::DownLeft => (Direction::Down, Direction::Left),
            ScriptDirection::UpRight => (Direction::Up, Direction::Right),
            ScriptDirection::UpLeft => (Direction::Up, Direction::Left),
            ScriptDirection::RightDown => (Direction::Right, Direction::Down),
            ScriptDirection::RightUp => (Direction::Right, Direction::Up),
            ScriptDirection::LeftDown => (Direction::Left, Direction::Down),
            ScriptDirection::LeftUp => (Direction::Left, Direction::Up),
        }
    }

    /// Obtain the line [`Direction`].
    pub fn line(&self) -> Direction {
        self.directions().0
    }

    /// Obtain the grapheme [`Direction`].
    pub fn grapheme(&self) -> Direction {
        self.directions().1
    }

    /// Return the enum as a [`&str`].
    #[allow(dead_code)]
    fn as_str(&self) -> &str {
        match self {
            ScriptDirection::DownRight => "DownRight",
            ScriptDirection::DownLeft => "DownLeft",
            ScriptDirection::UpRight => "UpRight",
            ScriptDirection::UpLeft => "UpLeft",
            ScriptDirection::RightDown => "RightDown",
            ScriptDirection::RightUp => "RightUp",
            ScriptDirection::LeftDown => "LeftDown",
            ScriptDirection::LeftUp => "LeftUp",
        }
    }
}

/// The possible categories for which the script can belong to.
///
/// Each script is assigned one writing system.
#[derive(Debug, Clone, PartialEq)]
pub enum WritingSystem {
    /// Abjad scripts containing only consonants, using optional diacritics for
    /// vowels.
    Abjad,

    /// Abugida scripts are syllabaries consisting of only consonants, using
    /// optional diacritics for vowels on either consonants.
    ///
    /// Also known as Alphasyllabary.
    Abugida,

    /// Alphabetic scripts consists of separate graphemes (not diacritics) for both
    /// consonants and vowels.
    Alphabetic,

    /// Featural scripts are alphabetets with finer details, such as voicing or
    /// place of articulation.
    Featural,

    /// Ideographic scripts including variants.
    Ideographic,

    /// Logographic scripts of both consonant-based and syllable-based variants.
    Logographic,

    /// Scripts of numerals, often included in other scripts.
    Numeral,

    /// Pictographic scripts including variants.
    Pictographic,

    /// SemiSyllabic scripts of consonant-vowel and onset-rime variants.
    SemiSyllabic,

    /// Shorthand scripts including variants.
    Shorthand,

    /// True Syllabic scripts..
    Syllabic,

    /// Mainly used for private use ISO 15924 codes, script independent symbols,
    /// scripts still to be deciphered..
    Special,
}

impl WritingSystem {
    /// Return the enum as a [`&str`].
    #[allow(dead_code)]
    fn as_str(&self) -> &str {
        match self {
            WritingSystem::Abjad => "Abjad",
            WritingSystem::Abugida => "Abugida",
            WritingSystem::Alphabetic => "Alphabetic",
            WritingSystem::Featural => "Featural",
            WritingSystem::Ideographic => "Ideographic",
            WritingSystem::Logographic => "Logographic",
            WritingSystem::Numeral => "Numeral",
            WritingSystem::Pictographic => "Pictographic",
            WritingSystem::SemiSyllabic => "SemiSyllabic",
            WritingSystem::Shorthand => "Shorthand",
            WritingSystem::Syllabic => "Syllabic",
            WritingSystem::Special => "Special",
        }
    }
}

/// Returns the boustrophedon data for the supplied language tag.
///
/// [`None`] indicates there is no script data for the language tag.
pub fn boustrophedon_data_for_language_tag(
    tag: &str,
    data: &BoustrophedonData,
    locale_expander: &LocaleExpander,
) -> Option<BoustrophedonProperties> {
    #[cfg(feature = "icu_locale_extend")]
    {
        let mut locale = Locale::try_from_str(tag).unwrap();
        if let Some(script) = locale.id.script {
            data.get(script.as_str()).cloned()
        } else {
            match locale_expander.maximize(&mut locale.id) {
                TransformResult::Modified => data.get(locale.id.script.unwrap().as_str()).cloned(),
                TransformResult::Unmodified => None,
            }
        }
    }

    #[cfg(not(feature = "icu_locale_extend"))]
    {
        let mut identifier = LanguageIdentifier::try_from_str(tag).unwrap();
        if let Some(script) = identifier.script {
            data.get(script.as_str()).cloned()
        } else {
            match locale_expander.maximize(&mut identifier) {
                TransformResult::Modified => data.get(identifier.script.unwrap().as_str()).cloned(),
                TransformResult::Unmodified => None,
            }
        }
    }
}

/// Indicates the boustrophedon style.
#[derive(Debug, Clone)]
pub enum Boustrophedon {
    /// The graphemes flip in the reverse direction.
    Mirror,

    /// The graphemes rotate 180 degrees.
    Reversed,

    /// The graphemes do not change direction or rotate.
    NoChange,
}

/// Simple struct containing the boustrophedon information.
///
/// A boustrophedon text is one in which alternating lines are written in the
/// opposite direction, starting on the opposite side.
#[derive(Debug, Clone)]
pub struct BoustrophedonProperties {
    /// The boustrophedon style used for the script.
    pub style: Boustrophedon,

    /// The directions used for the boustrophedon.
    pub directions: Vec<ScriptDirection>,
}

/// Boustrophedon information.
pub struct BoustrophedonData {
    data: HashMap<String, BoustrophedonProperties>,
}

impl BoustrophedonData {
    /// Create a new `BoustrophedonData` instance.
    pub fn new() -> BoustrophedonData {
        let mut data = HashMap::<String, BoustrophedonProperties>::with_capacity(8);
        data.insert(
            "Bopo".to_string(),
            BoustrophedonProperties {
                style: Boustrophedon::NoChange,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::RightDown],
            },
        );
        data.insert(
            "Egyp".to_string(),
            BoustrophedonProperties {
                style: Boustrophedon::NoChange,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::DownLeft],
            },
        );
        data.insert(
            "Grek".to_string(),
            BoustrophedonProperties {
                style: Boustrophedon::Mirror,
                directions: vec![ScriptDirection::DownRight],
            },
        );
        data.insert(
            "Inds".to_string(),
            BoustrophedonProperties {
                style: Boustrophedon::Mirror,
                directions: vec![ScriptDirection::DownRight],
            },
        );
        data.insert(
            "Ital".to_string(),
            BoustrophedonProperties {
                style: Boustrophedon::Mirror,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::DownLeft],
            },
        );
        data.insert(
            "Roro".to_string(),
            BoustrophedonProperties {
                style: Boustrophedon::Reversed,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::DownLeft],
            },
        );
        data.insert(
            "Runr".to_string(),
            BoustrophedonProperties {
                style: Boustrophedon::Mirror,
                directions: vec![ScriptDirection::DownLeft],
            },
        );
        data.insert(
            "Sarb".to_string(),
            BoustrophedonProperties {
                style: Boustrophedon::Mirror,
                directions: vec![ScriptDirection::DownRight],
            },
        );
        BoustrophedonData { data }
    }

    /// Obtain the script information.
    pub fn get(&self, script: &str) -> Option<&BoustrophedonProperties> {
        self.data.get(script)
    }

    /// Obtain the number of scripts.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Check if empty.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

impl Default for BoustrophedonData {
    fn default() -> Self {
        Self::new()
    }
}

/// Returns the script data for the supplied language tag.
///
/// [`None`] indicates there is no script data for the language tag.
pub fn script_data_for_language_tag(
    tag: &str,
    data: &ScriptData,
    locale_expander: &LocaleExpander,
) -> Option<ScriptProperties> {
    #[cfg(feature = "icu_locale_extend")]
    {
        let mut locale = Locale::try_from_str(tag).unwrap();
        if let Some(script) = locale.id.script {
            data.get(script.as_str()).cloned()
        } else {
            match locale_expander.maximize(&mut locale.id) {
                TransformResult::Modified => data.get(locale.id.script.unwrap().as_str()).cloned(),
                TransformResult::Unmodified => None,
            }
        }
    }

    #[cfg(not(feature = "icu_locale_extend"))]
    {
        let mut identifier = LanguageIdentifier::try_from_str(tag).unwrap();
        if let Some(script) = identifier.script {
            data.get(script.as_str()).cloned()
        } else {
            match locale_expander.maximize(&mut identifier) {
                TransformResult::Modified => data.get(identifier.script.unwrap().as_str()).cloned(),
                TransformResult::Unmodified => None,
            }
        }
    }
}

/// Simple struct containing the script information.
///
/// A script may have multiple flow directions. Several vertical grapheme script
/// languages adopted the `DownRight` flow direction due to limitations in
/// presenting vertical languages in computer applications.
#[derive(Debug, Clone)]
pub struct ScriptProperties {
    /// The primary writing system the script belongs to.
    pub writing_system: WritingSystem,

    /// The supported directions the script supports, with primary direction being
    /// the first entry.
    pub directions: Vec<ScriptDirection>,

    /// Start and end period using ISO date year.
    ///
    /// First value is `i64::MAX` that indicates unknown __start__ date for the
    /// script.
    /// Last value is `i64::MIN` that indicates unknown __end__ date and the script
    /// is no longer in use.
    /// Last value is `i64::MAX` that indicates to use today's year for the __end__
    /// date and the script is still in use.
    pub period: (i64, i64),

    /// The English name of the script.
    pub english: String,
}

/// Script information.
///
/// Note: Makes use of CLDR 48.2 (2026-03-30) and ISO 15924 for creating this
/// compiled data struct.
pub struct ScriptData {
    data: HashMap<String, ScriptProperties>,
}

impl ScriptData {
    /// Create a new `ScriptData` instance.
    pub fn new() -> ScriptData {
        let mut data = HashMap::<String, ScriptProperties>::with_capacity(217);
        data.insert(
            "Adlm".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                period: (1989, i64::MAX),
                english: "Adlam".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Afak".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                period: (1910, i64::MAX),
                english: "Afaka".to_string(),
            },
        );
        data.insert(
            "Aghb".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (400, 1200),
                english: "C1200ian Albanian".to_string(),
            },
        );
        data.insert(
            "Ahom".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1350, 1900),
                english: "Ahom".to_string(),
            },
        );
        data.insert(
            "Arab".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (200, i64::MAX),
                english: "Arabic".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Aran".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (1300, i64::MAX),
                english: "Nastaliq (Arabic)".to_string(),
            },
        );
        data.insert(
            "Armi".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (-800, 600),
                english: "Imperial Aramaic".to_string(),
            },
        );
        data.insert(
            "Armn".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                period: (405, i64::MAX),
                english: "Armenian".to_string(),
            },
        );
        data.insert(
            "Avst".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                period: (400, 1000),
                english: "Avestan".to_string(),
            },
        );
        data.insert(
            "Bali".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (914, i64::MAX),
                english: "Balinese".to_string(),
            },
        );
        data.insert(
            "Bamu".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                period: (1896, i64::MAX),
                english: "Bamum".to_string(),
            },
        );
        data.insert(
            "Bass".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1850, 2005),
                english: "Bassa Vah".to_string(),
            },
        );
        data.insert(
            "Batk".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1300, i64::MAX),
                english: "Batak".to_string(),
            },
        );
        data.insert(
            "Beng".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1100, i64::MAX),
                english: "Bangla".to_string(),
            },
        );
        data.insert(
            "Berf".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::RightDown],
                period: (1950, i64::MAX),
                english: "Beria Erfe".to_string(),
            },
        );
        data.insert(
            "Bhks".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1000, 1200),
                english: "Bhaiksuki".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Blis".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Ideographic,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::DownLeft],
                period: (1949, i64::MAX),
                english: "Blissymbols".to_string(),
            },
        );
        data.insert(
            "Bopo".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::SemiSyllabic,
                directions: vec![
                    ScriptDirection::DownRight,
                    ScriptDirection::DownLeft,
                    ScriptDirection::RightDown,
                    ScriptDirection::LeftDown,
                ],
                period: (1918, i64::MAX),
                english: "Bopomofo".to_string(),
            },
        );
        data.insert(
            "Brah".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (-300, 500),
                english: "Brahmi".to_string(),
            },
        );
        data.insert(
            "Brai".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::DownLeft],
                period: (1834, i64::MAX),
                english: "Braille".to_string(),
            },
        );
        data.insert(
            "Bugi".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1400, i64::MAX),
                english: "Buginese".to_string(),
            },
        );
        data.insert(
            "Buhd".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1300, i64::MAX),
                english: "Buhid".to_string(),
            },
        );
        data.insert(
            "Cakm".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (-600, i64::MAX),
                english: "Chakma".to_string(),
            },
        );
        data.insert(
            "Cans".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1840, i64::MAX),
                english: "Unified Canadian Aboriginal Syllabics".to_string(),
            },
        );
        data.insert(
            "Cari".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::DownLeft],
                period: (-700, -100),
                english: "Carian".to_string(),
            },
        );
        data.insert(
            "Cham".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (350, i64::MAX),
                english: "Cham".to_string(),
            },
        );
        data.insert(
            "Cher".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                period: (1820, i64::MAX),
                english: "Cherokee".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Chis".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (i64::MAX, i64::MAX),
                english: "Chorasmian".to_string(),
            },
        );
        data.insert(
            "Chrs".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (-550, 1200),
                english: "Chorasmian".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Cirt".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                period: (1937, i64::MAX),
                english: "Cirth".to_string(),
            },
        );
        data.insert(
            "Copt".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (100, i64::MAX),
                english: "Coptic".to_string(),
            },
        );
        data.insert(
            "Cpmn".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                period: (-1550, -1050),
                english: "Cypro-Minoan".to_string(),
            },
        );
        data.insert(
            "Cprt".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownLeft],
                period: (-1100, -400),
                english: "Cypriot".to_string(),
            },
        );
        data.insert(
            "Cyrl".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (893, i64::MAX),
                english: "Cyrillic".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Cyrs".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (893, i64::MAX),
                english: "Cyrillic (Old Church Slavonic variant)".to_string(),
            },
        );
        data.insert(
            "Deva".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1000, i64::MAX),
                english: "Devanagari (Nagari)".to_string(),
            },
        );
        data.insert(
            "Diak".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (900, 1927),
                english: "Dives Akuru".to_string(),
            },
        );
        data.insert(
            "Dogr".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (i64::MIN, 1900),
                english: "Dogra".to_string(),
            },
        );
        data.insert(
            "Dsrt".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1845, i64::MAX),
                english: "Deseret (Mormon)".to_string(),
            },
        );
        data.insert(
            "Dupl".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Special,
                directions: vec![ScriptDirection::DownRight],
                period: (1860, i64::MAX),
                english: "Duployan shorthand, Duployan stenography".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Egyd".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![ScriptDirection::DownRight],
                period: (-650, 500),
                english: "Egyptian demotic".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Egyh".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![
                    ScriptDirection::DownRight,
                    ScriptDirection::RightDown, // Stopped by -1802
                ],
                period: (-3200, 300),
                english: "Egyptian hieratic".to_string(),
            },
        );
        data.insert(
            "Egyp".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::DownLeft],
                period: (-3250, 400),
                english: "Egyptian hieroglyphs".to_string(),
            },
        );
        data.insert(
            "Elba".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1700, 1800),
                english: "Elbasan".to_string(),
            },
        );
        data.insert(
            "Elym".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (-200, 300),
                english: "Elymaic".to_string(),
            },
        );
        data.insert(
            "Ethi".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (0, i64::MAX),
                english: "Ethiopic (Geʻez)".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Gara".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                period: (1961, i64::MAX),
                english: "Garay".to_string(),
            },
        );
        data.insert(
            "Geok".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (430, i64::MAX),
                english: "Khutsuri (Asomtavruli and Nuskhuri)".to_string(),
            },
        );
        data.insert(
            "Geor".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (430, i64::MAX),
                english: "Georgian (Mkhedruli and Mtavruli)".to_string(),
            },
        );
        data.insert(
            "Glag".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (862, 1500),
                english: "Glagolitic".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Gong".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1750, i64::MAX),
                english: "Gunjala Gondi".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Gonm".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1918, i64::MAX),
                english: "Masaram Gondi".to_string(),
            },
        );
        data.insert(
            "Goth".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (350, 600),
                english: "Gothic".to_string(),
            },
        );
        data.insert(
            "Gran".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (700, i64::MAX),
                english: "Grantha".to_string(),
            },
        );
        data.insert(
            "Grek".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (-800, i64::MAX),
                english: "Greek".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Gujr".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1592, i64::MAX),
                english: "Gujarati".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Gukn".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (i64::MAX, i64::MAX),
                english: "Gurung Khema".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Guru".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1500, i64::MAX),
                english: "Gurmukhi".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Hanb".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![
                    ScriptDirection::DownRight,
                    ScriptDirection::DownLeft,
                    ScriptDirection::LeftDown,
                    ScriptDirection::RightDown,
                ],
                period: (-1300, i64::MAX),
                english: "Han with Bopomofo (alias for Han + Bopomofo)".to_string(),
            },
        );
        data.insert(
            "Hang".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![
                    ScriptDirection::LeftDown,
                    ScriptDirection::DownRight,
                    ScriptDirection::RightDown, // Historical
                ],
                period: (1443, i64::MAX),
                english: "Hangul (Hangŭl, Hangeul)".to_string(),
            },
        );
        data.insert(
            "Hani".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                period: (-1300, i64::MAX),
                english: "Han (Hanzi, Kanji, Hanja)".to_string(),
            },
        );
        data.insert(
            "Hano".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![
                    ScriptDirection::UpRight,
                    ScriptDirection::UpLeft,
                    ScriptDirection::DownRight,
                ],
                period: (1300, i64::MAX),
                english: "Hanunoo (Hanunóo)".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Hans".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownLeft],
                period: (1956, i64::MAX),
                english: "Han (Simplified variant)".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Hant".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownLeft],
                period: (1979, i64::MAX),
                english: "Han (Traditional variant)".to_string(),
            },
        );
        data.insert(
            "Hatr".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (-98, 257),
                english: "Hatran".to_string(),
            },
        );
        data.insert(
            "Hebr".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (135, i64::MAX),
                english: "Hebrew".to_string(),
            },
        );
        data.insert(
            "Hira".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                period: (800, i64::MAX),
                english: "Hiragana".to_string(),
            },
        );
        data.insert(
            "Hluw".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![ScriptDirection::DownRight],
                period: (-1400, -700),
                english: "Anatolian Hieroglyphs (Luwian Hieroglyphs, Hittite Hieroglyphs)"
                    .to_string(),
            },
        );
        data.insert(
            "Hmng".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::SemiSyllabic,
                directions: vec![ScriptDirection::DownRight],
                period: (1959, i64::MAX),
                english: "Pahawh Hmong".to_string(),
            },
        );
        data.insert(
            "Hmnp".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                period: (1980, i64::MAX),
                english: "Nyiakeng Puachue Hmong".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Hntl".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1830, i64::MAX),
                english: "Han (Traditional variant) with Latin (alias for Hant + Latn)".to_string(),
            },
        );
        data.insert(
            "Hikt".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                period: (800, i64::MAX),
                english: "Japanese syllabaries (alias for Hiragana + Katakana)".to_string(),
            },
        );
        data.insert(
            "Hung".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                period: (900, i64::MAX),
                english: "Old Hungarian (Hungarian Runic)".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Inds".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Special,
                directions: vec![ScriptDirection::DownRight],
                period: (-2800, -1900),
                english: "Indus (Harappan)".to_string(),
            },
        );
        data.insert(
            "Ital".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownLeft, ScriptDirection::DownRight],
                period: (-700, 0),
                english: "Old Italic (Etruscan, Oscan, etc.)".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Jamo".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                period: (1443, i64::MAX),
                english: "Jamo (alias for Jamo subset of Hangul)".to_string(),
            },
        );
        data.insert(
            "Java".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (-1500, i64::MAX),
                english: "Javanese".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Jpan".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                period: (300, i64::MAX),
                english: "Japanese (alias for Han + Hiragana + Katakana)".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Jurc".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![ScriptDirection::LeftDown],
                period: (1100, 1600),
                english: "Jurchen".to_string(),
            },
        );
        data.insert(
            "Kali".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1962, i64::MAX),
                english: "Kayah Li".to_string(),
            },
        );
        data.insert(
            "Kana".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                period: (800, i64::MAX),
                english: "Katakana".to_string(),
            },
        );
        data.insert(
            "Kawi".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (700, 1600),
                english: "Kawi".to_string(),
            },
        );
        data.insert(
            "Khar".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownLeft],
                period: (-400, 300),
                english: "Kharoshthi".to_string(),
            },
        );
        data.insert(
            "Khmr".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (611, i64::MAX),
                english: "Khmer".to_string(),
            },
        );
        data.insert(
            "Khoj".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1400, 2000),
                english: "Khojki".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Kitl".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![ScriptDirection::LeftDown],
                period: (920, 1191),
                english: "Khitan large script".to_string(),
            },
        );
        data.insert(
            "Kits".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![ScriptDirection::LeftDown],
                period: (900, 1200),
                english: "Khitan small script".to_string(),
            },
        );
        data.insert(
            "Knda".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (300, i64::MAX),
                english: "Kannada".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Kore".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![
                    ScriptDirection::LeftDown,
                    ScriptDirection::DownRight,
                    ScriptDirection::RightDown, // Historical
                ],
                period: (1443, i64::MAX),
                english: "Korean (alias for Hangul + Han)".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Kpel".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                period: (1935, i64::MAX),
                english: "Kpelle".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Krai".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1920, i64::MAX),
                english: "Kirat Rai".to_string(),
            },
        );
        data.insert(
            "Kthi".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1500, 1950),
                english: "Kaithi".to_string(),
            },
        );
        data.insert(
            "Lana".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1300, i64::MAX),
                english: "Tai Tham (Lanna)".to_string(),
            },
        );
        data.insert(
            "Laoo".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1497, i64::MAX),
                english: "Lao".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Latf".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1500, 1941),
                english: "Latin (Fraktur variant)".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Latg".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1571, i64::MAX),
                english: "Latin (Gaelic variant)".to_string(),
            },
        );
        data.insert(
            "Latn".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (-700, i64::MAX),
                english: "Latin".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Leke".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1800, i64::MAX),
                english: "Leke".to_string(),
            },
        );
        data.insert(
            "Lepc".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1700, i64::MAX),
                english: "Lepcha (Róng)".to_string(),
            },
        );
        data.insert(
            "Limb".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1740, i64::MAX),
                english: "Limbu".to_string(),
            },
        );
        data.insert(
            "Lina".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                period: (-1800, -1450),
                english: "Linear A".to_string(),
            },
        );
        data.insert(
            "Linb".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                period: (-1450, -1200),
                english: "Linear B".to_string(),
            },
        );
        data.insert(
            "Lisu".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1915, i64::MAX),
                english: "Lisu (Fraser)".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Loma".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (i64::MAX, i64::MAX),
                english: "Loma".to_string(),
            },
        );
        data.insert(
            "Lyci".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (-500, -200),
                english: "Lycian".to_string(),
            },
        );
        data.insert(
            "Lydi".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                period: (-700, -200),
                english: "Lydian".to_string(),
            },
        );
        data.insert(
            "Mahj".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1100, i64::MAX),
                english: "Mahajani".to_string(),
            },
        );
        data.insert(
            "Maka".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1600, 1900),
                english: "Makasar".to_string(),
            },
        );
        data.insert(
            "Mand".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                period: (100, i64::MAX),
                english: "Mandaic, Mandaean".to_string(),
            },
        );
        data.insert(
            "Mani".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (200, 1000),
                english: "Manichaean".to_string(),
            },
        );
        data.insert(
            "Marc".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (700, 1000),
                english: "Marchen".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Maya".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![ScriptDirection::RightDown],
                period: (-300, 1600),
                english: "Mayan hieroglyphs".to_string(),
            },
        );
        data.insert(
            "Medf".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1936, i64::MAX),
                english: "Medefaidrin (Oberi Okaime, Oberi Ɔkaimɛ)".to_string(),
            },
        );
        data.insert(
            "Mend".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownLeft],
                period: (1917, i64::MAX),
                english: "Mende Kikakui".to_string(),
            },
        );
        data.insert(
            "Merc".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownLeft],
                period: (-300, 600),
                english: "Meroitic Cursive".to_string(),
            },
        );
        data.insert(
            "Mero".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownLeft],
                period: (-300, 600),
                english: "Meroitic Hieroglyphs".to_string(),
            },
        );
        data.insert(
            "Mlym".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (830, i64::MAX),
                english: "Malayalam".to_string(),
            },
        );
        data.insert(
            "Modi".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1200, 1950),
                english: "Modi, Moḍī".to_string(),
            },
        );
        data.insert(
            "Mong".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::RightDown, ScriptDirection::DownRight],
                period: (1204, i64::MAX),
                english: "Mongolian".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Moon".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::DownLeft],
                period: (1845, i64::MAX),
                english: "Moon (Moon code, Moon script, Moon type)".to_string(),
            },
        );
        data.insert(
            "Mroo".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1980, i64::MAX),
                english: "Mro, Mru".to_string(),
            },
        );
        data.insert(
            "Mtei".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (500, i64::MAX),
                english: "Meitei Mayek (Meithei, Meetei)".to_string(),
            },
        );
        data.insert(
            "Mult".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1700, 2000),
                english: "Multani".to_string(),
            },
        );
        data.insert(
            "Mymr".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (600, i64::MAX),
                english: "Myanmar (Burmese)".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Nagm".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1982, i64::MAX),
                english: "Nag Mundari".to_string(),
            },
        );
        data.insert(
            "Nand".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1000, 1900),
                english: "Nandinagari".to_string(),
            },
        );
        data.insert(
            "Narb".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (-800, 400),
                english: "Old North Arabian (Ancient North Arabian)".to_string(),
            },
        );
        data.insert(
            "Nbat".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (-200, 400),
                english: "Nabataean".to_string(),
            },
        );
        data.insert(
            "Newa".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (900, 2000),
                english: "Newa, Newar, Newari, Nepāla lipi".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Nkdb".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Pictographic,
                directions: vec![ScriptDirection::DownRight],
                period: (30, i64::MAX),
                english: "Naxi Dongba (Nakhi Tomba)".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Nkgb".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownLeft],
                period: (i64::MAX, i64::MAX),
                english: "Naxi Geba (Nakhi Geba)".to_string(),
            },
        );
        data.insert(
            "Nkoo".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                period: (1949, i64::MAX),
                english: "N’Ko".to_string(),
            },
        );
        data.insert(
            "Nshu".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::LeftDown],
                period: (1644, 2004),
                english: "Nüshu".to_string(),
            },
        );
        data.insert(
            "Ogam".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::UpRight, ScriptDirection::DownRight],
                period: (300, 1000),
                english: "Ogham".to_string(),
            },
        );
        data.insert(
            "Olck".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1925, i64::MAX),
                english: "Ol Chiki (Ol Cemet’, Ol, Santali)".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Onao".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1981, i64::MAX),
                english: "Ol Onal".to_string(),
            },
        );
        data.insert(
            "Orkh".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                period: (700, 1000),
                english: "Old Turkic, Orkhon Runic".to_string(),
            },
        );
        data.insert(
            "Orya".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1300, i64::MAX),
                english: "Oriya (Odia)".to_string(),
            },
        );
        data.insert(
            "Osge".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (2006, i64::MAX),
                english: "Osage".to_string(),
            },
        );
        data.insert(
            "Osma".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1922, 1972),
                english: "Osmanya".to_string(),
            },
        );
        data.insert(
            "Ougr".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::RightDown, ScriptDirection::DownLeft],
                period: (700, 1800),
                english: "Old Uyghur".to_string(),
            },
        );
        data.insert(
            "Palm".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (-100, -300),
                english: "Palmyrene".to_string(),
            },
        );
        data.insert(
            "Pauc".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1902, 1950),
                english: "Pau Cin Hau".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Pcun".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Ideographic,
                directions: vec![ScriptDirection::DownLeft, ScriptDirection::DownRight],
                period: (-3350, -3000),
                english: "Proto-Cuneiform".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Pelm".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Ideographic,
                directions: vec![ScriptDirection::DownRight],
                period: (-3100, -2900),
                english: "Proto-Elamite".to_string(),
            },
        );
        data.insert(
            "Perm".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1372, 1700),
                english: "Old Permic".to_string(),
            },
        );
        data.insert(
            "Phag".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::RightDown],
                period: (1269, 1660),
                english: "Phags-pa".to_string(),
            },
        );
        data.insert(
            "Phli".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (-200, 600),
                english: "Inscriptional Pahlavi".to_string(),
            },
        );
        data.insert(
            "Phlp".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (550, 700),
                english: "Psalter Pahlavi".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Phlv".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (200, 1100),
                english: "Book Pahlavi".to_string(),
            },
        );
        data.insert(
            "Phnx".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (-1050, -146),
                english: "Phoenician".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Piqd".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1989, i64::MAX),
                english: "Klingon (KLI pIqaD)".to_string(),
            },
        );
        data.insert(
            "Plrd".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1936, i64::MAX),
                english: "Miao (Pollard)".to_string(),
            },
        );
        data.insert(
            "Prti".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (100, 400),
                english: "Inscriptional Parthian".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Psin".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft, ScriptDirection::DownRight],
                period: (-1900, -1600),
                english: "Proto-Sinaitic".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Ranj".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1100, i64::MAX),
                english: "Ranjana".to_string(),
            },
        );
        data.insert(
            "Rjng".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1700, i64::MAX),
                english: "Rejang (Redjang, Kaganga)".to_string(),
            },
        );
        data.insert(
            "Rohg".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                period: (1980, i64::MAX),
                english: "Hanifi Rohingya".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Roro".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Special,
                directions: vec![ScriptDirection::DownLeft, ScriptDirection::DownRight],
                period: (i64::MIN, 1870),
                english: "Rongorongo".to_string(),
            },
        );
        data.insert(
            "Runr".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                period: (150, 1100),
                english: "Runic".to_string(),
            },
        );
        data.insert(
            "Samr".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (300, i64::MAX),
                english: "Samaritan".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Sara".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownLeft],
                period: (1937, i64::MAX),
                english: "Sarati".to_string(),
            },
        );
        data.insert(
            "Sarb".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (-2000, 600),
                english: "Old South Arabian".to_string(),
            },
        );
        data.insert(
            "Saur".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1800, i64::MAX),
                english: "Saurashtra".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Seal".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::RightDown],
                period: (-500, 200),
                english: "(Small) Seal".to_string(),
            },
        );
        data.insert(
            "Sgnw".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Featural,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::RightDown],
                period: (1974, i64::MAX),
                english: "SignWriting".to_string(),
            },
        );
        data.insert(
            "Shaw".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1960, i64::MAX),
                english: "Shavian (Shaw)".to_string(),
            },
        );
        data.insert(
            "Shrd".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (700, i64::MAX),
                english: "Sharada, Śāradā".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Shui".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![ScriptDirection::LeftDown],
                period: (i64::MAX, i64::MAX),
                english: "Shuishu".to_string(),
            },
        );
        data.insert(
            "Sidd".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (550, 1200),
                english: "Siddham, Siddhaṃ, Siddhamātṛkā".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Sidt".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                period: (-500, -150),
                english: "Sidetic".to_string(),
            },
        );
        data.insert(
            "Sind".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1500, i64::MAX),
                english: "Khudawadi, Sindhi".to_string(),
            },
        );
        data.insert(
            "Sinh".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (700, i64::MAX),
                english: "Sinhala".to_string(),
            },
        );
        data.insert(
            "Sogd".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::RightDown, ScriptDirection::DownLeft],
                period: (100, 1200),
                english: "Sogdian".to_string(),
            },
        );
        data.insert(
            "Sogo".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::RightDown, ScriptDirection::DownLeft],
                period: (100, 1200),
                english: "Old Sogdian".to_string(),
            },
        );
        data.insert(
            "Sora".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1936, i64::MAX),
                english: "Sora Sompeng".to_string(),
            },
        );
        data.insert(
            "Soyo".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1686, 1800),
                english: "Soyombo".to_string(),
            },
        );
        data.insert(
            "Sund".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1300, i64::MAX),
                english: "Sundanese".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Sunu".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1942, i64::MAX),
                english: "Sunuwar".to_string(),
            },
        );
        data.insert(
            "Sylo".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1400, i64::MAX),
                english: "Syloti Nagri".to_string(),
            },
        );
        data.insert(
            "Syrc".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (0, i64::MAX),
                english: "Syriac".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Syre".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (0, i64::MAX),
                english: "Syriac (Estrangelo variant)".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Syrj".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (0, i64::MAX),
                english: "Syriac (Western variant)".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Syrn".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (0, i64::MAX),
                english: "Syriac (Eastern variant)".to_string(),
            },
        );
        data.insert(
            "Tagb".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1300, i64::MAX),
                english: "Tagbanwa".to_string(),
            },
        );
        data.insert(
            "Takr".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1600, i64::MAX),
                english: "Takri, Ṭākrī, Ṭāṅkrī".to_string(),
            },
        );
        data.insert(
            "Tale".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1200, i64::MAX),
                english: "Tai Le".to_string(),
            },
        );
        data.insert(
            "Talu".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1950, i64::MAX),
                english: "New Tai Lue".to_string(),
            },
        );
        data.insert(
            "Taml".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (400, i64::MAX),
                english: "Tamil".to_string(),
            },
        );
        data.insert(
            "Tang".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                period: (1036, 1502),
                english: "Tangut".to_string(),
            },
        );
        data.insert(
            "Tavt".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1500, i64::MAX),
                english: "Tai Viet".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Tayo".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                period: (1500, i64::MAX),
                english: "Tai Yo".to_string(),
            },
        );
        data.insert(
            "Telu".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1300, i64::MAX),
                english: "Telugu".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Teng".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1937, i64::MAX),
                english: "Tengwar".to_string(),
            },
        );
        data.insert(
            "Tfng".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![
                    ScriptDirection::LeftUp,
                    ScriptDirection::LeftDown,
                    ScriptDirection::UpLeft,
                    ScriptDirection::DownLeft,
                    ScriptDirection::DownRight,
                ],
                period: (-600, i64::MAX),
                english: "Tifinagh (Berber)".to_string(),
            },
        );
        data.insert(
            "Tglg".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1300, i64::MAX),
                english: "Tagalog (Baybayin, Alibata)".to_string(),
            },
        );
        data.insert(
            "Thaa".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownLeft],
                period: (1700, i64::MAX),
                english: "Thaana".to_string(),
            },
        );
        data.insert(
            "Thai".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (1283, i64::MAX),
                english: "Thai".to_string(),
            },
        );
        data.insert(
            "Tibt".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (620, i64::MAX),
                english: "Tibetan".to_string(),
            },
        );
        data.insert(
            "Tirh".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (600, i64::MAX),
                english: "Tirhuta".to_string(),
            },
        );
        data.insert(
            "Tnsa".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1990, i64::MAX),
                english: "Tangsa".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Todr".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1700, i64::MAX),
                english: "Todhri".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Tols".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1999, i64::MAX),
                english: "Tolong Siki".to_string(),
            },
        );
        data.insert(
            "Toto".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (2015, i64::MAX),
                english: "Toto".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Tutg".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (800, i64::MAX),
                english: "Tulu-Tigalari".to_string(),
            },
        );
        data.insert(
            "Ugar".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownRight],
                period: (-1400, -1190),
                english: "Ugaritic".to_string(),
            },
        );
        data.insert(
            "Vaii".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                period: (1830, i64::MAX),
                english: "Vai".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Visp".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1867, i64::MAX),
                english: "Visible Speech".to_string(),
            },
        );
        data.insert(
            "Vith".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1825, 1909),
                english: "Vithkuqi".to_string(),
            },
        );
        data.insert(
            "Wara".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (1950, i64::MAX),
                english: "Warang Citi (Varang Kshiti)".to_string(),
            },
        );
        data.insert(
            "Wcho".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                period: (2001, i64::MAX),
                english: "Wancho".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Wole".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                period: (1910, 1950),
                english: "Woleai".to_string(),
            },
        );
        data.insert(
            "Xpeo".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                period: (-525, -330),
                english: "Old Persian".to_string(),
            },
        );
        data.insert(
            "Xsux".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Logographic,
                directions: vec![ScriptDirection::DownRight],
                period: (-2900, 100),
                english: "Cuneiform, Sumero-Akkadian".to_string(),
            },
        );
        data.insert(
            "Yezi".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                period: (1200, i64::MAX),
                english: "Yezidi".to_string(),
            },
        );
        data.insert(
            "Yiii".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Syllabic,
                directions: vec![ScriptDirection::DownLeft],
                period: (1400, i64::MAX),
                english: "Yi".to_string(),
            },
        );
        data.insert(
            "Zanb".to_string(),
            ScriptProperties {
                writing_system: WritingSystem::Abugida,
                directions: vec![ScriptDirection::DownRight],
                period: (i64::MAX, i64::MIN),
                english: "Zanabazar Square (Zanabazarin Dörböljin Useg, Xewtee Dörböljin Bicig, Horizontal Square Script)".to_string(),
            },
        );
        ScriptData { data }
    }

    /// Obtain the script information.
    pub fn get(&self, script: &str) -> Option<&ScriptProperties> {
        self.data.get(script)
    }

    /// Obtain the number of scripts.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Check if empty.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

impl Default for ScriptData {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_count() {
        let data = ScriptData::new();
        assert_eq!(data.len(), 217, "Should have 217 entries.");
    }

    #[test]
    fn boustrophedon_count() {
        let data = BoustrophedonData::new();
        assert_eq!(data.len(), 8, "Should have 8 entries.");
    }
}
