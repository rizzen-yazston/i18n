// This file is part of `i18n_localiser-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_localiser-rizzen-yazston` crate.

use i18n_core::{Category, ScriptData, ScriptDirection};
use std::collections::HashMap;

/// A data provider for script information.
///
/// Note: Makes use of CLDR 48.2 (2026-03-30) and ISO 15924 for creating this
/// compiled data struct.
pub struct DataProvider {
    data: HashMap<String, ScriptData>,
}

impl DataProvider {
    /// Create a new `DataProvider` instance.
    pub fn new() -> DataProvider {
        let mut data = HashMap::<String, ScriptData>::new();
        data.insert(
            "Adlm".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Adlam".to_string(),
            },
        );
        data.insert(
            "Aghb".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Caucasian Albanian".to_string(),
            },
        );
        data.insert(
            "Ahom".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Ahom".to_string(),
            },
        );
        data.insert(
            "Arab".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Arabic".to_string(),
            },
        );
        data.insert(
            "Armi".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Imperial Aramaic".to_string(),
            },
        );
        data.insert(
            "Armn".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Armenian".to_string(),
            },
        );
        data.insert(
            "Avst".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Avestan".to_string(),
            },
        );
        data.insert(
            "Bali".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Balinese".to_string(),
            },
        );
        data.insert(
            "Bamu".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Bamum".to_string(),
            },
        );
        data.insert(
            "Bass".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Bassa Vah".to_string(),
            },
        );
        data.insert(
            "Batk".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Batak".to_string(),
            },
        );
        data.insert(
            "Beng".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Bangla".to_string(),
            },
        );
        data.insert(
            "Berf".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Beria Erfe".to_string(),
            },
        );
        data.insert(
            "Bhks".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Bhaiksuki".to_string(),
            },
        );
        data.insert(
            "Bopo".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::DownLeft],
                historic: false,
                english: "Bopomofo".to_string(),
            },
        );
        data.insert(
            "Brah".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Brahmi".to_string(),
            },
        );
        data.insert(
            // Not in the CLDR.
            "Brai".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::DownLeft],
                historic: false,
                english: "Braille".to_string(),
            },
        );
        data.insert(
            "Bugi".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Buginese".to_string(),
            },
        );
        data.insert(
            "Buhd".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Buhid".to_string(),
            },
        );
        data.insert(
            "Cakm".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Chakma".to_string(),
            },
        );
        data.insert(
            "Cans".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Unified Canadian Aboriginal Syllabics".to_string(),
            },
        );
        data.insert(
            "Cari".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::DownLeft],
                historic: true,
                english: "Carian".to_string(),
            },
        );
        data.insert(
            "Cham".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Cham".to_string(),
            },
        );
        data.insert(
            "Cher".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Cherokee".to_string(),
            },
        );
        data.insert(
            "Chrs".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Chorasmian".to_string(),
            },
        );
        data.insert(
            "Copt".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Coptic".to_string(),
            },
        );
        data.insert(
            "Cpmn".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Cypro-Minoan".to_string(),
            },
        );
        data.insert(
            "Cprt".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Cypriot".to_string(),
            },
        );
        data.insert(
            "Cyrl".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Cyrillic".to_string(),
            },
        );
        data.insert(
            "Cyrs".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Cyrillic (Old Church Slavonic variant)".to_string(),
            },
        );
        data.insert(
            "Deva".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Devanagari (Nagari)".to_string(),
            },
        );
        data.insert(
            "Diak".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Dives Akuru".to_string(),
            },
        );
        data.insert(
            "Dogr".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Dogra".to_string(),
            },
        );
        data.insert(
            "Dsrt".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Deseret (Mormon)".to_string(),
            },
        );
        data.insert(
            "Dupl".to_string(),
            ScriptData {
                category: Category::Special,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Duployan shorthand, Duployan stenography".to_string(),
            },
        );
        data.insert(
            "Egyd".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![
                    ScriptDirection::DownRight,
                    ScriptDirection::DownLeft, // Boustrophedon
                ],
                historic: true,
                english: "Egyptian demotic".to_string(),
            },
        );
        data.insert(
            "Egyh".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![
                    ScriptDirection::DownRight,
                    ScriptDirection::DownLeft, // Boustrophedon
                ],
                historic: true,
                english: "Egyptian hieratic".to_string(),
            },
        );
        data.insert(
            "Egyp".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![
                    ScriptDirection::DownRight,
                    ScriptDirection::DownLeft, // Boustrophedon
                ],
                historic: true,
                english: "Egyptian hieroglyphs".to_string(),
            },
        );
        data.insert(
            "Elba".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Elbasan".to_string(),
            },
        );
        data.insert(
            "Elym".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Elymaic".to_string(),
            },
        );
        data.insert(
            "Ethi".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Ethiopic (Geʻez)".to_string(),
            },
        );
        data.insert(
            "Gara".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Garay".to_string(),
            },
        );
        data.insert(
            "Geok".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Khutsuri (Asomtavruli and Nuskhuri)".to_string(),
            },
        );
        data.insert(
            "Geor".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Georgian (Mkhedruli and Mtavruli)".to_string(),
            },
        );
        data.insert(
            "Glag".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Glagolitic".to_string(),
            },
        );
        data.insert(
            "Gong".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Gunjala Gondi".to_string(),
            },
        );
        data.insert(
            "Gonm".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Masaram Gondi".to_string(),
            },
        );
        data.insert(
            "Goth".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Gothic".to_string(),
            },
        );
        data.insert(
            "Gran".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Grantha".to_string(),
            },
        );
        data.insert(
            "Grek".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![
                    ScriptDirection::DownRight,
                    ScriptDirection::DownLeft, // Boustrophedon
                ],
                historic: false,
                english: "Greek".to_string(),
            },
        );
        data.insert(
            "Gujr".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Gujarati".to_string(),
            },
        );
        data.insert(
            "Gukn".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Gurung Khema".to_string(),
            },
        );
        data.insert(
            "Guru".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Gurmukhi".to_string(),
            },
        );
        data.insert(
            "Hanb".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![
                    ScriptDirection::DownRight,
                    ScriptDirection::DownLeft,
                    ScriptDirection::LeftDown,
                    ScriptDirection::RightDown,
                ],
                historic: false,
                english: "Han with Bopomofo (alias for Han + Bopomofo)".to_string(),
            },
        );
        data.insert(
            "Hang".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![
                    ScriptDirection::LeftDown,
                    ScriptDirection::DownRight,
                    ScriptDirection::RightDown, // Historical
                ],
                historic: false,
                english: "Hangul (Hangŭl, Hangeul)".to_string(),
            },
        );
        data.insert(
            "Hani".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                historic: false,
                english: "Han (Hanzi, Kanji, Hanja)".to_string(),
            },
        );
        data.insert(
            "Hano".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![
                    ScriptDirection::UpRight,
                    ScriptDirection::UpLeft,
                    ScriptDirection::DownRight,
                ],
                historic: false,
                english: "Hanunoo (Hanunóo)".to_string(),
            },
        );
        data.insert(
            "Hans".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                historic: false,
                english: "Han (Simplified variant)".to_string(),
            },
        );
        data.insert(
            "Hant".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                historic: false,
                english: "Han (Traditional variant)".to_string(),
            },
        );
        data.insert(
            "Hatr".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Hatran".to_string(),
            },
        );
        data.insert(
            "Hebr".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Hebrew".to_string(),
            },
        );
        data.insert(
            "Hira".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                historic: false,
                english: "Hiragana".to_string(),
            },
        );
        data.insert(
            "Hluw".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![
                    ScriptDirection::DownRight,
                    ScriptDirection::DownLeft,  // Boustrophedon
                    ScriptDirection::RightDown, // Monuments
                ],
                historic: true,
                english: "Anatolian Hieroglyphs (Luwian Hieroglyphs, Hittite Hieroglyphs)"
                    .to_string(),
            },
        );
        data.insert(
            "Hmng".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Pahawh Hmong".to_string(),
            },
        );
        data.insert(
            "Hmnp".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Nyiakeng Puachue Hmong".to_string(),
            },
        );
        data.insert(
            "Hntl".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Han (Traditional variant) with Latin (alias for Hant + Latn)".to_string(),
            },
        );
        data.insert(
            "Hikt".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                historic: false,
                english: "Japanese syllabaries (alias for Hiragana + Katakana)".to_string(),
            },
        );
        data.insert(
            "Hung".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Old Hungarian (Hungarian Runic)".to_string(),
            },
        );
        data.insert(
            "Inds".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownLeft, ScriptDirection::DownRight],
                historic: true,
                english: "Indus (Harappan)".to_string(),
            },
        );
        data.insert(
            "Ital".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownLeft, ScriptDirection::DownRight],
                historic: true,
                english: "Old Italic (Etruscan, Oscan, etc.)".to_string(),
            },
        );
        data.insert(
            "Jamo".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                historic: false,
                english: "Jamo (alias for Jamo subset of Hangul)".to_string(),
            },
        );
        data.insert(
            "Java".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Javanese".to_string(),
            },
        );
        data.insert(
            "Jpan".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                historic: false,
                english: "Japanese (alias for Han + Hiragana + Katakana)".to_string(),
            },
        );
        data.insert(
            "Jurc".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::LeftDown],
                historic: true,
                english: "Jurchen".to_string(),
            },
        );
        data.insert(
            "Kali".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Kayah Li".to_string(),
            },
        );
        data.insert(
            "Kana".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                historic: false,
                english: "Katakana".to_string(),
            },
        );
        data.insert(
            "Kawi".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Kawi".to_string(),
            },
        );
        data.insert(
            "Khar".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Kharoshthi".to_string(),
            },
        );
        data.insert(
            "Khmr".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Khmer".to_string(),
            },
        );
        data.insert(
            "Khoj".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Khojki".to_string(),
            },
        );
        data.insert(
            "Kitl".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::LeftDown],
                historic: true,
                english: "Khitan large script".to_string(),
            },
        );
        data.insert(
            "Kits".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::LeftDown],
                historic: true,
                english: "Khitan small script".to_string(),
            },
        );
        data.insert(
            "Knda".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Kannada".to_string(),
            },
        );
        data.insert(
            "Kore".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![
                    ScriptDirection::LeftDown,
                    ScriptDirection::DownRight,
                    ScriptDirection::RightDown, // Historical
                ],
                historic: false,
                english: "Korean (alias for Hangul + Han)".to_string(),
            },
        );
        data.insert(
            "Kpel".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Kpelle".to_string(),
            },
        );
        data.insert(
            "Krai".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Kirat Rai".to_string(),
            },
        );
        data.insert(
            "Kthi".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Kaithi".to_string(),
            },
        );
        data.insert(
            "Lana".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Tai Tham (Lanna)".to_string(),
            },
        );
        data.insert(
            "Laoo".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Lao".to_string(),
            },
        );
        data.insert(
            "Latf".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Latin (Fraktur variant)".to_string(),
            },
        );
        data.insert(
            "Latg".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Latin (Gaelic variant)".to_string(),
            },
        );
        data.insert(
            "Latn".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Latin".to_string(),
            },
        );
        data.insert(
            "Leke".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Leke".to_string(),
            },
        );
        data.insert(
            "Lepc".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Lepcha (Róng)".to_string(),
            },
        );
        data.insert(
            "Limb".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Limbu".to_string(),
            },
        );
        data.insert(
            "Lina".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Linear A".to_string(),
            },
        );
        data.insert(
            "Linb".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Linear B".to_string(),
            },
        );
        data.insert(
            "Lisu".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Lisu (Fraser)".to_string(),
            },
        );
        data.insert(
            "Loma".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Loma".to_string(),
            },
        );
        data.insert(
            "Lyci".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Lycian".to_string(),
            },
        );
        data.insert(
            "Lydi".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Lydian".to_string(),
            },
        );
        data.insert(
            "Mahj".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Mahajani".to_string(),
            },
        );
        data.insert(
            "Maka".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Makasar".to_string(),
            },
        );
        data.insert(
            "Mand".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Mandaic, Mandaean".to_string(),
            },
        );
        data.insert(
            "Mani".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Manichaean".to_string(),
            },
        );
        data.insert(
            "Marc".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Marchen".to_string(),
            },
        );
        data.insert(
            "Maya".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::RightDown],
                historic: true,
                english: "Mayan hieroglyphs".to_string(),
            },
        );
        data.insert(
            "Medf".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Medefaidrin (Oberi Okaime, Oberi Ɔkaimɛ)".to_string(),
            },
        );
        data.insert(
            "Mend".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Mende Kikakui".to_string(),
            },
        );
        data.insert(
            "Merc".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Meroitic Cursive".to_string(),
            },
        );
        data.insert(
            "Mero".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Meroitic Hieroglyphs".to_string(),
            },
        );
        data.insert(
            "Mlym".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Malayalam".to_string(),
            },
        );
        data.insert(
            "Modi".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Modi, Moḍī".to_string(),
            },
        );
        data.insert(
            "Mong".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::RightDown, ScriptDirection::DownRight],
                historic: false,
                english: "Mongolian".to_string(),
            },
        );
        data.insert(
            "Moon".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::DownLeft],
                historic: false,
                english: "Moon (Moon code, Moon script, Moon type)".to_string(),
            },
        );
        data.insert(
            "Mroo".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Mro, Mru".to_string(),
            },
        );
        data.insert(
            "Mtei".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Meitei Mayek (Meithei, Meetei)".to_string(),
            },
        );
        data.insert(
            "Mult".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Multani".to_string(),
            },
        );
        data.insert(
            "Mymr".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Myanmar (Burmese)".to_string(),
            },
        );
        data.insert(
            "Nagm".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Nag Mundari".to_string(),
            },
        );
        data.insert(
            "Nand".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Nandinagari".to_string(),
            },
        );
        data.insert(
            "Narb".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Old North Arabian (Ancient North Arabian)".to_string(),
            },
        );
        data.insert(
            "Nbat".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Nabataean".to_string(),
            },
        );
        data.insert(
            "Newa".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Newa, Newar, Newari, Nepāla lipi".to_string(),
            },
        );
        data.insert(
            "Nkdb".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Naxi Dongba (Nakhi Tomba)".to_string(),
            },
        );
        data.insert(
            "Nkgb".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Naxi Geba (Nakhi Geba)".to_string(),
            },
        );
        data.insert(
            "Nkoo".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "N’Ko".to_string(),
            },
        );
        data.insert(
            "Nshu".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::LeftDown],
                historic: true,
                english: "Nüshu".to_string(),
            },
        );
        data.insert(
            "Ogam".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::UpRight, ScriptDirection::DownRight],
                historic: true,
                english: "Ogham".to_string(),
            },
        );
        data.insert(
            "Olck".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Ol Chiki (Ol Cemet’, Ol, Santali)".to_string(),
            },
        );
        data.insert(
            "Onao".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Ol Onal".to_string(),
            },
        );
        data.insert(
            "Orkh".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Old Turkic, Orkhon Runic".to_string(),
            },
        );
        data.insert(
            "Orya".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Oriya (Odia)".to_string(),
            },
        );
        data.insert(
            "Osge".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Osage".to_string(),
            },
        );
        data.insert(
            "Osma".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Osmanya".to_string(),
            },
        );
        data.insert(
            "Ougr".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::RightDown, ScriptDirection::DownLeft],
                historic: true,
                english: "Old Uyghur".to_string(),
            },
        );
        data.insert(
            "Palm".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Palmyrene".to_string(),
            },
        );
        data.insert(
            "Pauc".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Pau Cin Hau".to_string(),
            },
        );
        data.insert(
            "Pcun".to_string(),
            ScriptData {
                category: Category::Ideographic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Proto-Cuneiform".to_string(),
            },
        );
        data.insert(
            "Pelm".to_string(),
            ScriptData {
                category: Category::Ideographic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Proto-Elamite".to_string(),
            },
        );
        data.insert(
            "Perm".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Old Permic".to_string(),
            },
        );
        data.insert(
            "Phag".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::RightDown],
                historic: true,
                english: "Phags-pa".to_string(),
            },
        );
        data.insert(
            "Phli".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Inscriptional Pahlavi".to_string(),
            },
        );
        data.insert(
            "Phlp".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Psalter Pahlavi".to_string(),
            },
        );
        data.insert(
            "Phlv".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Book Pahlavi".to_string(),
            },
        );
        data.insert(
            "Phnx".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Phoenician".to_string(),
            },
        );
        data.insert(
            "Plrd".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Miao (Pollard)".to_string(),
            },
        );
        data.insert(
            "Piqd".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Klingon (KLI pIqaD)".to_string(),
            },
        );
        data.insert(
            "Prti".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Inscriptional Parthian".to_string(),
            },
        );
        data.insert(
            "Prti".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Inscriptional Parthian".to_string(),
            },
        );
        data.insert(
            "Psin".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Proto-Sinaitic".to_string(),
            },
        );
        data.insert(
            "Ranj".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Ranjana".to_string(),
            },
        );
        data.insert(
            "Rjng".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Rejang (Redjang, Kaganga)".to_string(),
            },
        );
        data.insert(
            "Rohg".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Hanifi Rohingya".to_string(),
            },
        );
        data.insert(
            "Roro".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::DownLeft, ScriptDirection::DownRight],
                historic: true,
                english: "Rongorongo".to_string(),
            },
        );
        data.insert(
            "Runr".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![
                    ScriptDirection::DownRight,
                    ScriptDirection::DownLeft, // Boustrophedon
                ],
                historic: true,
                english: "Runic".to_string(),
            },
        );
        data.insert(
            "Samr".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Samaritan".to_string(),
            },
        );
        data.insert(
            "Sara".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Sarati".to_string(),
            },
        );
        data.insert(
            "Sarb".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Old South Arabian".to_string(),
            },
        );
        data.insert(
            "Saur".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Saurashtra".to_string(),
            },
        );
        data.insert(
            "Seal".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::RightDown],
                historic: true,
                english: "(Small) Seal".to_string(),
            },
        );
        data.insert(
            "Sgnw".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::DownRight, ScriptDirection::RightDown],
                historic: false,
                english: "SignWriting".to_string(),
            },
        );
        data.insert(
            "Shaw".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Shavian (Shaw)".to_string(),
            },
        );
        data.insert(
            "Shrd".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Sharada, Śāradā".to_string(),
            },
        );
        data.insert(
            "Shui".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::LeftDown],
                historic: false,
                english: "Shuishu".to_string(),
            },
        );
        data.insert(
            "Sidd".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Siddham, Siddhaṃ, Siddhamātṛkā".to_string(),
            },
        );
        data.insert(
            "Sidt".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                historic: true,
                english: "Sidetic".to_string(),
            },
        );
        data.insert(
            "Sind".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Khudawadi, Sindhi".to_string(),
            },
        );
        data.insert(
            "Sinh".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Sinhala".to_string(),
            },
        );
        data.insert(
            "Sogd".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::RightDown, ScriptDirection::DownLeft],
                historic: true,
                english: "Sogdian".to_string(),
            },
        );
        data.insert(
            "Sogo".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::RightDown, ScriptDirection::DownLeft],
                historic: true,
                english: "Old Sogdian".to_string(),
            },
        );
        data.insert(
            "Sora".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Sora Sompeng".to_string(),
            },
        );
        data.insert(
            "Soyo".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Soyombo".to_string(),
            },
        );
        data.insert(
            "Sund".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Sundanese".to_string(),
            },
        );
        data.insert(
            "Sunu".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Sunuwar".to_string(),
            },
        );
        data.insert(
            "Sylo".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Syloti Nagri".to_string(),
            },
        );
        data.insert(
            "Syrc".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Syriac".to_string(),
            },
        );
        data.insert(
            "Syre".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Syriac (Estrangelo variant)".to_string(),
            },
        );
        data.insert(
            "Syrj".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Syriac (Western variant)".to_string(),
            },
        );
        data.insert(
            "Syrn".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Syriac (Eastern variant)".to_string(),
            },
        );
        data.insert(
            "Tagb".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Tagbanwa".to_string(),
            },
        );
        data.insert(
            "Takr".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Takri, Ṭākrī, Ṭāṅkrī".to_string(),
            },
        );
        data.insert(
            "Tale".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Tai Le".to_string(),
            },
        );
        data.insert(
            "Talu".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "New Tai Lue".to_string(),
            },
        );
        data.insert(
            "Taml".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Tamil".to_string(),
            },
        );
        data.insert(
            "Tang".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                historic: true,
                english: "Tangut".to_string(),
            },
        );
        data.insert(
            "Tavt".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Tai Viet".to_string(),
            },
        );
        data.insert(
            "Tayo".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::LeftDown, ScriptDirection::DownRight],
                historic: true,
                english: "Tai Yo".to_string(),
            },
        );
        data.insert(
            "Telu".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Telugu".to_string(),
            },
        );
        data.insert(
            "Teng".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Tengwar".to_string(),
            },
        );
        data.insert(
            "Tfng".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![
                    ScriptDirection::LeftUp,
                    ScriptDirection::LeftDown,
                    ScriptDirection::UpLeft,
                    ScriptDirection::DownLeft,
                    ScriptDirection::DownRight,
                ],
                historic: false,
                english: "Tifinagh (Berber)".to_string(),
            },
        );
        data.insert(
            "Tglg".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Tagalog (Baybayin, Alibata)".to_string(),
            },
        );
        data.insert(
            "Thaa".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Thaana".to_string(),
            },
        );
        data.insert(
            "Thai".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Thai".to_string(),
            },
        );
        data.insert(
            "Tibt".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Tibetan".to_string(),
            },
        );
        data.insert(
            "Tirh".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Tirhuta".to_string(),
            },
        );
        data.insert(
            "Tnsa".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Tangsa".to_string(),
            },
        );
        data.insert(
            "Todr".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Todhri".to_string(),
            },
        );
        data.insert(
            "Tols".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Tolong Siki".to_string(),
            },
        );
        data.insert(
            "Toto".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Toto".to_string(),
            },
        );
        data.insert(
            "Tutg".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Tulu-Tigalari".to_string(),
            },
        );
        data.insert(
            "Ugar".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Ugaritic".to_string(),
            },
        );
        data.insert(
            "Vaii".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Vai".to_string(),
            },
        );
        data.insert(
            "Visp".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Visible Speech".to_string(),
            },
        );
        data.insert(
            "Vith".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Vithkuqi".to_string(),
            },
        );
        data.insert(
            "Wara".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Warang Citi (Varang Kshiti)".to_string(),
            },
        );
        data.insert(
            "Wcho".to_string(),
            ScriptData {
                category: Category::Alphabetic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Wancho".to_string(),
            },
        );
        data.insert(
            "Wole".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                historic: false,
                english: "Woleai".to_string(),
            },
        );
        data.insert(
            "Xpeo".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Old Persian".to_string(),
            },
        );
        data.insert(
            "Xsux".to_string(),
            ScriptData {
                category: Category::Logographic,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Cuneiform, Sumero-Akkadian".to_string(),
            },
        );
        data.insert(
            "Yezi".to_string(),
            ScriptData {
                category: Category::Abjad,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Yezidi".to_string(),
            },
        );
        data.insert(
            "Yiii".to_string(),
            ScriptData {
                category: Category::Syllabic,
                directions: vec![ScriptDirection::DownLeft],
                historic: false,
                english: "Yi".to_string(),
            },
        );
        data.insert(
            "Zanb".to_string(),
            ScriptData {
                category: Category::Abugida,
                directions: vec![ScriptDirection::DownRight],
                historic: true,
                english: "Zanabazar Square (Zanabazarin Dörböljin Useg, Xewtee Dörböljin Bicig, Horizontal Square Script)".to_string(),
            },
        );
        DataProvider { data }
    }

    /// Obtain the script information.
    pub fn get(&self, script: &str) -> Option<&ScriptData> {
        self.data.get(script)
    }
}

impl Default for DataProvider {
    fn default() -> Self {
        Self::new()
    }
}
