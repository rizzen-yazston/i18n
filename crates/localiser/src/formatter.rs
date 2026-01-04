// This file is part of `i18n_localiser-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_localiser-rizzen-yazston` crate.

// Future feature option: language tag wrapping

#![allow(unexpected_cfgs)]

use crate::{CommandRegistry, FormatterError, Localiser, NodeType, Tree};
use fixed_decimal::{DoublePrecision, FixedDecimal, SignDisplay};
#[allow(unused_imports)]
use i18n_lexer::{DataProvider, IcuDataProvider, Token, TokenType};
use i18n_utility::{parse_iso_date_time, LanguageTag, PlaceholderValue};
use icu_calendar::{types::Time, Date, DateTime, Iso};
use icu_datetime::{
    options::length::{Bag, Date as DateLength, Time as TimeLength},
    DateFormatter, DateTimeFormatter, TimeFormatter,
};
use icu_decimal::{options, FixedDecimalFormatter};
use icu_plurals::{PluralCategory, PluralRules};
use icu_provider::prelude::DataLocale;

#[cfg(not(feature = "extend"))]
use icu_locid::LanguageIdentifier as IcuLanguage;

#[cfg(feature = "extend")]
use icu_locid::Locale as IcuLanguage;

#[cfg(feature = "log")]
use log::{debug, trace};

use std::collections::HashMap;

#[cfg(not(feature = "sync"))]
use std::rc::Rc as RefCount;

#[cfg(feature = "sync")]
#[cfg(target_has_atomic = "ptr")]
use std::sync::Arc as RefCount;

pub(crate) struct Formatter {
    language_tag: RefCount<LanguageTag>,
    icu_language: RefCount<IcuLanguage>,
    patterns: HashMap<String, Vec<PatternPart>>,
    numbers: Vec<String>,
    selectors: Vec<HashMap<String, String>>,
}

impl Formatter {
    /// Creates a Formatter for a language string using parsing results. During the
    /// creation of the formatter for the supplied string, the semantic analyse is
    /// done.
    pub fn try_new(
        localiser: &Localiser,
        string: &str,
        language_tag: &RefCount<LanguageTag>,
    ) -> Result<Formatter, FormatterError> {
        #[cfg(feature = "log")]
        debug!(
            "Creating formatter for language tag '{}'",
            language_tag.as_str()
        );

        #[cfg(feature = "log")]
        trace!("String: {}", string);

        let tree = Tree::try_new(string, localiser.grammar(), localiser.icu_data_provider())?;

        #[cfg(feature = "log")]
        trace!("Resulting Tree: {:?}", tree);

        if !tree.has_grammar() {
            return Err(FormatterError::NoGrammar);
        }
        let icu_language = localiser.language_tag_registry().icu_language(language_tag);
        let mut patterns = HashMap::<String, Vec<PatternPart>>::new();
        patterns.insert("_".to_string(), Vec::<PatternPart>::new()); // Insert empty main pattern.
        let mut numbers = Vec::<String>::new();
        let mut selectors = Vec::<HashMap<String, String>>::new();
        let option_selectors = OptionSelectors {
            valid_plurals: vec!["zero", "one", "two", "few", "many", "other"],
            calendars: vec![
                "gregorian",
                "buddhist",
                "japanese",
                "ethiopian",
                "indian",
                "coptic",
                "iso",
            ],
        };
        if tree.node_type(&0) != &NodeType::Root {
            return Err(FormatterError::InvalidRoot);
        }

        // Process substrings first if present.
        // Root has String and optional NamedGroup
        let root_children = tree.children(&0);
        if root_children.len() > 1 {
            #[cfg(feature = "log")]
            trace!("Processing NamedGroup.");

            let named_strings = tree.children(&root_children[1]);
            for named in named_strings.iter() {
                // every child is a NamedString
                let mut pattern = Vec::<PatternPart>::new();

                // Get NamedString identifier and check it is not already present.
                let identifier = tree.first(named).unwrap();

                // Two children: Identifier, String
                let identifier_token = tree.token(&tree.tokens(identifier).unwrap()[0]);
                if patterns.contains_key(identifier_token.string.as_str()) {
                    return Err(FormatterError::NamedStringIdentifier(
                        identifier_token.string.as_str().to_string(),
                    ));
                }

                // Got NamedString identifier
                let string = tree.last(named).unwrap();
                let children = tree.children(string);
                for child in children.iter() {
                    let node_type = tree.node_type(child);
                    if node_type == &NodeType::Text {
                        part_text(&mut pattern, &tree, child)?;
                    } else if node_type == &NodeType::NumberSign {
                        let len = numbers.len();
                        numbers.push(String::new());
                        pattern.push(PatternPart::NumberSign(len));
                    } else if node_type == &NodeType::Pattern {
                        part_pattern(
                            &mut pattern,
                            &patterns,
                            &tree,
                            child,
                            &mut selectors,
                            &option_selectors,
                            &icu_language,
                        )?;
                    } else if node_type == &NodeType::Command {
                        part_command(&mut pattern, &tree, child, localiser.command_registry())?;
                    } else {
                        // Should never reach
                        return Err(FormatterError::InvalidNode(NodeType::String));
                    }
                }
                patterns.insert(identifier_token.string.as_str().to_string(), pattern);
            }
        };

        // Now process main string.
        #[cfg(feature = "log")]
        trace!("Processing main string");

        let mut pattern = Vec::<PatternPart>::new();
        let children = tree.children(&root_children[0]);
        for child in children.iter() {
            if tree.node_type(child) == &NodeType::Text {
                part_text(&mut pattern, &tree, child)?;
            } else if tree.node_type(child) == &NodeType::Pattern {
                part_pattern(
                    &mut pattern,
                    &patterns,
                    &tree,
                    child,
                    &mut selectors,
                    &option_selectors,
                    &icu_language,
                )?;
            } else if tree.node_type(child) == &NodeType::Command {
                part_command(&mut pattern, &tree, child, localiser.command_registry())?;
            } else {
                // Should never reach
                return Err(FormatterError::InvalidNode(NodeType::String));
            }
        }
        patterns.insert("_".to_string(), pattern);
        Ok(Formatter {
            language_tag: RefCount::clone(language_tag),
            icu_language,
            patterns,
            numbers,
            selectors,
        })
    }

    /// Format the language string with supplied values as
    /// [`HashMap`]`<`[`String`]`, `[`PlaceholderValue`]`>`.
    pub fn format(
        &mut self,
        localiser: &Localiser,
        values: &HashMap<String, PlaceholderValue>,
    ) -> Result<(String, &RefCount<LanguageTag>), FormatterError> {
        let pattern_string = self.format_pattern(localiser, values, "_")?;
        Ok((pattern_string, &self.language_tag))
    }

    // Internal methods

    fn part_ref(&self, string: &str, index: &usize) -> Option<&PatternPart> {
        if let Some(pattern) = self.patterns.get(string) {
            if let Some(part) = pattern.get(*index) {
                return Some(part);
            }
        }
        None
    }

    fn format_pattern(
        &mut self,
        localiser: &Localiser,
        values: &HashMap<String, PlaceholderValue>,
        named: &str,
    ) -> Result<String, FormatterError> {
        let mut string = String::new();
        let mut _len = 0usize;
        {
            let Some(pattern) = self.patterns.get(named) else {
                return Err(FormatterError::PatternNamed(named.to_string()));
            };
            _len = pattern.len();
        }
        let mut i = 0usize;
        while i < _len {
            let Some(part) = self.part_ref(named, &i) else {
                return Err(FormatterError::PatternPart(named.to_string(), i));
            };
            match part {
                PatternPart::Text(text) => {
                    #[cfg(feature = "log")]
                    trace!("Formatting PatternPart::Text");

                    string.push_str(text.as_str());
                }
                PatternPart::PatternString(placeholder) => {
                    #[cfg(feature = "log")]
                    trace!("Formatting PatternPart::PatternString");

                    let Some(value) = values.get(placeholder) else {
                        return Err(FormatterError::PlaceholderValue(
                            "PatternString".to_string(),
                            placeholder.to_string(),
                        ));
                    };
                    match value {
                        PlaceholderValue::String(value) => string.push_str(value),
                        PlaceholderValue::TaggedString(value) => string.push_str(value.as_str()),
                        PlaceholderValue::Localised(value, _) => string.push_str(value.as_str()),
                        _ => return Err(FormatterError::InvalidValue("PatternString".to_string())),
                    }
                }
                PatternPart::PatternDecimal {
                    placeholder,
                    sign,
                    group,
                } => {
                    #[cfg(feature = "log")]
                    trace!("Formatting PatternPart::PatternDecimal");

                    let Some(value) = values.get(placeholder) else {
                        return Err(FormatterError::PlaceholderValue(
                            "PatternDecimal".to_string(),
                            placeholder.to_string(),
                        ));
                    };
                    let data_locale = DataLocale::from(RefCount::as_ref(&self.icu_language));
                    let mut options: options::FixedDecimalFormatterOptions = Default::default();
                    if group.is_some() {
                        options.grouping_strategy = group.unwrap();
                    }
                    let fdf = self.fixed_decimal_formatter(localiser, &data_locale, options)?;
                    match value {
                        PlaceholderValue::FixedDecimal(number) => {
                            let fixed_decimal = &mut number.clone();
                            if sign.is_some() {
                                fixed_decimal.apply_sign_display(sign.unwrap());
                            }
                            let number_string = fdf.format(fixed_decimal).to_string();
                            string.push_str(number_string.as_str());
                        }
                        PlaceholderValue::Unsigned(number) => {
                            let mut fixed_decimal = FixedDecimal::from(*number);
                            if sign.is_some() {
                                fixed_decimal.apply_sign_display(sign.unwrap());
                            }
                            let number_string = fdf.format(&fixed_decimal).to_string();
                            string.push_str(number_string.as_str());
                        }
                        PlaceholderValue::Integer(number) => {
                            let mut fixed_decimal = FixedDecimal::from(*number);
                            if sign.is_some() {
                                fixed_decimal.apply_sign_display(sign.unwrap());
                            }
                            let number_string = fdf.format(&fixed_decimal).to_string();
                            string.push_str(number_string.as_str());
                        }
                        PlaceholderValue::Float(number) => {
                            // Precision is always Floating, for other precisions options use
                            // PlaceholderFixedDecimal
                            let mut fixed_decimal =
                                FixedDecimal::try_from_f64(*number, DoublePrecision::Floating)?;
                            if sign.is_some() {
                                fixed_decimal.apply_sign_display(sign.unwrap());
                            }
                            let number_string = fdf.format(&fixed_decimal).to_string();
                            string.push_str(number_string.as_str());
                        }
                        _ => {
                            return Err(FormatterError::InvalidValue("PatternDecimal".to_string()))
                        }
                    }
                }
                PatternPart::PatternDateTime {
                    placeholder,
                    length_date,
                    length_time,
                    calendar,
                } => {
                    #[cfg(feature = "log")]
                    trace!("Formatting PatternPart::PatternDateTime");

                    // TODO: add more options as they become non-experimental.
                    // TODO: implement hour for Time/DateTime when no longer experimental
                    let Some(value) = values.get(placeholder) else {
                        return Err(FormatterError::PlaceholderValue(
                            "PatternDateTime".to_string(),
                            placeholder.to_string(),
                        ));
                    };
                    let length_date = match length_date {
                        None => DateLength::Medium,
                        Some(result) => *result,
                    };
                    let length_time = match length_time {
                        None => TimeLength::Medium,
                        Some(result) => *result,
                    };
                    let options = Bag::from_date_time_style(length_date, length_time);
                    let data_locale = match calendar {
                        None => DataLocale::from(RefCount::as_ref(&self.icu_language)),
                        Some(locale) => DataLocale::from(locale),
                    };
                    match value {
                        PlaceholderValue::DateTime(date_time) => {
                            let dtf = self.date_time_formatter(localiser, &data_locale, options)?;
                            let date_string = dtf.format_to_string(&date_time.to_any())?;
                            string.push_str(date_string.as_str());
                        }
                        PlaceholderValue::Date(date) => {
                            let df = self.date_formatter(localiser, &data_locale, length_date)?;
                            let date_string = df.format_to_string(&date.to_any())?;
                            string.push_str(date_string.as_str());
                        }
                        PlaceholderValue::Time(time) => {
                            let tf = self.time_formatter(localiser, &data_locale, length_time)?;
                            let date_string = tf.format_to_string(time);
                            string.push_str(date_string.as_str());
                        }
                        PlaceholderValue::String(value) => {
                            // At least either the date or time must be specified, else error is
                            //returned.
                            let (_, _, year, month, day, _, hour, minute, second, nanosecond, _) =
                                parse_iso_date_time(value)?;
                            if year.is_some() {
                                let date: Date<Iso> = Date::try_new_iso_date(
                                    year.unwrap(),
                                    month.unwrap_or(1),
                                    day.unwrap_or(1),
                                )?;
                                if hour.is_some() {
                                    // date and time
                                    let time: Time = Time::try_new(
                                        hour.unwrap(),
                                        minute.unwrap_or(0),
                                        second.unwrap_or(0),
                                        nanosecond.unwrap_or(0),
                                    )?;
                                    let date_time = DateTime::<Iso>::new(date, time);
                                    let dtf =
                                        self.date_time_formatter(localiser, &data_locale, options)?;
                                    let date_string = dtf.format_to_string(&date_time.to_any())?;
                                    string.push_str(date_string.as_str());
                                } else {
                                    // date only
                                    let df =
                                        self.date_formatter(localiser, &data_locale, length_date)?;
                                    let date_string = df.format_to_string(&date.to_any())?;
                                    string.push_str(date_string.as_str());
                                }
                            } else if hour.is_some() {
                                // time only
                                let time: Time = Time::try_new(
                                    hour.unwrap(),
                                    minute.unwrap_or(0),
                                    second.unwrap_or(0),
                                    nanosecond.unwrap_or(0),
                                )?;
                                let tf =
                                    self.time_formatter(localiser, &data_locale, length_time)?;
                                let date_string = tf.format_to_string(&time);
                                string.push_str(date_string.as_str());
                            }
                        }
                        _ => {
                            return Err(FormatterError::InvalidValue("PatternDateTime".to_string()))
                        }
                    }
                }
                PatternPart::PatternComplex {
                    placeholder,
                    complex,
                    selectors,
                } => {
                    #[cfg(feature = "log")]
                    trace!("Formatting PatternPart::PatternComplex");

                    let Some(value) = values.get(placeholder) else {
                        return Err(FormatterError::PlaceholderValue(
                            "PatternComplex".to_string(),
                            placeholder.to_string(),
                        ));
                    };
                    let selectors_index = selectors;
                    let data_locale = DataLocale::from(RefCount::as_ref(&self.icu_language));
                    match complex {
                        ComplexType::Plural => {
                            let plurals = self.plural_rules_cardinal(localiser, &data_locale)?;
                            match value {
                                PlaceholderValue::FixedDecimal(number) => self.find_number_sign(
                                    localiser,
                                    values,
                                    &mut string,
                                    number,
                                    plurals,
                                    &data_locale,
                                    *selectors_index,
                                )?,
                                PlaceholderValue::Unsigned(number) => {
                                    let fixed_decimal = FixedDecimal::from(*number);
                                    self.find_number_sign(
                                        localiser,
                                        values,
                                        &mut string,
                                        &fixed_decimal,
                                        plurals,
                                        &data_locale,
                                        *selectors_index,
                                    )?;
                                }
                                PlaceholderValue::Integer(number) => {
                                    let fixed_decimal = FixedDecimal::from(*number);
                                    self.find_number_sign(
                                        localiser,
                                        values,
                                        &mut string,
                                        &fixed_decimal,
                                        plurals,
                                        &data_locale,
                                        *selectors_index,
                                    )?;
                                }
                                PlaceholderValue::Float(number) => {
                                    let fixed_decimal = FixedDecimal::try_from_f64(
                                        *number,
                                        DoublePrecision::Floating,
                                    )?;
                                    self.find_number_sign(
                                        localiser,
                                        values,
                                        &mut string,
                                        &fixed_decimal,
                                        plurals,
                                        &data_locale,
                                        *selectors_index,
                                    )?;
                                }
                                _ => {
                                    return Err(FormatterError::InvalidValue(
                                        "PatternPlural".to_string(),
                                    ))
                                }
                            }
                        }
                        ComplexType::Ordinal => {
                            // Only positive integers and zero are allowed.
                            let plurals = self.plural_rules_ordinal(localiser, &data_locale)?;
                            match value {
                                PlaceholderValue::Unsigned(number) => {
                                    let fixed_decimal = FixedDecimal::from(*number);
                                    self.find_number_sign(
                                        localiser,
                                        values,
                                        &mut string,
                                        &fixed_decimal,
                                        plurals,
                                        &data_locale,
                                        *selectors_index,
                                    )?;
                                }
                                _ => {
                                    return Err(FormatterError::InvalidValue(
                                        "PatternOrdinal".to_string(),
                                    ))
                                }
                            }
                        }
                        ComplexType::Select => {
                            match value {
                                PlaceholderValue::String(value) => {
                                    self.select(
                                        localiser,
                                        values,
                                        &mut string,
                                        value,
                                        *selectors_index,
                                    )?;
                                }
                                PlaceholderValue::TaggedString(value) => {
                                    // LanguageTag is not used, and TaggedString is just treated as
                                    // String for the selector
                                    self.select(
                                        localiser,
                                        values,
                                        &mut string,
                                        value.as_string(),
                                        *selectors_index,
                                    )?;
                                }
                                PlaceholderValue::Localised(localised, _) => {
                                    // LanguageTag is not used, and TaggedString is just treated as
                                    // String for the selector
                                    self.select(
                                        localiser,
                                        values,
                                        &mut string,
                                        localised,
                                        *selectors_index,
                                    )?;
                                }
                                _ => {
                                    return Err(FormatterError::InvalidValue(
                                        "PatternSelect".to_string(),
                                    ))
                                }
                            }
                        }
                    }
                }
                PatternPart::NumberSign(index) => {
                    #[cfg(feature = "log")]
                    trace!("Formatting PatternPart::NumberSign");

                    let Some(number_string) = self.numbers.get(*index) else {
                        return Err(FormatterError::NumberSignString(*index));
                    };
                    string.push_str(number_string.as_str());
                }
                PatternPart::Command { strings } => {
                    #[cfg(feature = "log")]
                    trace!("Formatting PatternPart::Command");

                    let mut parameters = Vec::<PlaceholderValue>::new();
                    let mut iterator = strings.iter();

                    // First string is always command identifier.
                    let first = iterator.next().unwrap();
                    let command = match first {
                        PlaceholderValue::String(string) => string,

                        // Never reached. Always PlaceholderValue::String.
                        _ => return Err(FormatterError::NeverReached),
                    };
                    parameters.push(first.clone());

                    // If parameter is same as placeholder, take the placeholder value instead.
                    for parameter in iterator {
                        let string = match parameter {
                            PlaceholderValue::String(string) => string,

                            // Never reached. Always PlaceholderValue::String.
                            _ => return Err(FormatterError::NeverReached),
                        };
                        if let Some(value) = values.get(string) {
                            parameters.push(value.clone());
                        } else {
                            parameters.push(parameter.clone());
                        }
                    }
                    let function = localiser.command_registry().command(command)?;
                    string.push_str(&function(parameters)?);
                }
            }
            i += 1;
        }
        Ok(string)
    }

    #[allow(clippy::too_many_arguments)]
    fn find_number_sign(
        &mut self,
        localiser: &Localiser,
        values: &HashMap<String, PlaceholderValue>,
        string: &mut String,
        fixed_decimal: &FixedDecimal,
        plurals: PluralRules,
        data_locale: &DataLocale,
        selectors_index: usize,
    ) -> Result<(), FormatterError> {
        let mut _named = String::new();

        // Format number using graphemes of the locale.
        let fdf = self.fixed_decimal_formatter(localiser, data_locale, Default::default())?;
        let number_string = fdf.format(fixed_decimal).to_string();
        let category = plural_category(plurals.category_for(fixed_decimal)).to_string();

        // Get the named string, and locate number signs to update the string.
        {
            let Some(selectors) = self.selectors.get(selectors_index) else {
                return Err(FormatterError::SelectorsIndex(selectors_index));
            };
            let Some(named) = selectors.get(&category) else {
                return Err(FormatterError::SelectorsIndexNamed(
                    category,
                    selectors_index,
                ));
            };
            _named = named.to_string();
        }
        {
            let mut _len = 0usize;
            {
                let Some(pattern) = self.patterns.get(&_named) else {
                    return Err(FormatterError::PatternNamed(_named));
                };
                _len = pattern.len();
            }
            let mut i = 0usize;
            while i < _len {
                let mut _part: Option<&PatternPart> = None;
                {
                    let Some(part) = self.part_ref(&_named, &i) else {
                        return Err(FormatterError::PatternPart(_named, i));
                    };
                    _part = Some(part);
                }
                if let PatternPart::NumberSign(index) = _part.unwrap() {
                    self.update_number_part(*index, &number_string)?
                }
                i += 1;
            }
        }
        let part_string = self.format_pattern(localiser, values, &_named)?;
        string.push_str(part_string.as_str());
        Ok(())
    }

    fn select(
        &mut self,
        localiser: &Localiser,
        values: &HashMap<String, PlaceholderValue>,
        string: &mut String,
        string_value: &String,
        selectors_index: usize,
    ) -> Result<(), FormatterError> {
        // Get the named string, and locate number signs to update the string.
        let Some(selectors) = self.selectors.get(selectors_index) else {
            return Err(FormatterError::SelectorsIndex(selectors_index));
        };
        let Some(named) = selectors.get(string_value) else {
            return Err(FormatterError::SelectorsIndexNamed(
                string_value.to_string(),
                selectors_index,
            ));
        };
        let part_string = self.format_pattern(localiser, values, &named.to_string())?;
        string.push_str(part_string.as_str());
        Ok(())
    }

    fn update_number_part(
        &mut self,
        index: usize,
        number_string: &String,
    ) -> Result<(), FormatterError> {
        let Some(number_string_mut) = self.numbers.get_mut(index) else {
            return Err(FormatterError::NumberSignString(index));
        };
        *number_string_mut = number_string.to_string();
        Ok(())
    }

    fn fixed_decimal_formatter(
        &self,
        localiser: &Localiser,
        _data_locale: &DataLocale,
        _options: options::FixedDecimalFormatterOptions,
    ) -> Result<FixedDecimalFormatter, FormatterError> {
        match localiser.icu_data_provider().data_provider() {
            #[cfg(feature = "icu_compiled_data")]
            DataProvider::Internal => Ok(FixedDecimalFormatter::try_new(_data_locale, _options)?),

            #[cfg(feature = "blob")]
            DataProvider::Blob(provider) => {
                Ok(FixedDecimalFormatter::try_new_with_buffer_provider(
                    provider,
                    _data_locale,
                    _options,
                )?)
            }

            #[cfg(feature = "fs")]
            DataProvider::Fs(provider) => Ok(FixedDecimalFormatter::try_new_with_buffer_provider(
                provider,
                _data_locale,
                _options,
            )?),

            #[allow(unreachable_patterns)]
            _ => Err(FormatterError::NoIcuProvider),
        }
    }

    fn date_time_formatter(
        &self,
        localiser: &Localiser,
        _data_locale: &DataLocale,
        _options: Bag,
    ) -> Result<DateTimeFormatter, FormatterError> {
        match localiser.icu_data_provider().data_provider() {
            #[cfg(feature = "icu_compiled_data")]
            DataProvider::Internal => {
                Ok(DateTimeFormatter::try_new(_data_locale, _options.into())?)
            }

            #[cfg(feature = "blob")]
            DataProvider::Blob(provider) => Ok(DateTimeFormatter::try_new_with_buffer_provider(
                provider,
                _data_locale,
                _options.into(),
            )?),

            #[cfg(feature = "fs")]
            DataProvider::Fs(provider) => Ok(DateTimeFormatter::try_new_with_buffer_provider(
                provider,
                _data_locale,
                _options.into(),
            )?),

            #[allow(unreachable_patterns)]
            _ => Err(FormatterError::NoIcuProvider),
        }
    }

    fn date_formatter(
        &self,
        localiser: &Localiser,
        _data_locale: &DataLocale,
        _length_date: icu_datetime::options::length::Date,
    ) -> Result<DateFormatter, FormatterError> {
        match localiser.icu_data_provider().data_provider() {
            #[cfg(feature = "icu_compiled_data")]
            DataProvider::Internal => Ok(DateFormatter::try_new_with_length(
                _data_locale,
                _length_date,
            )?),

            #[cfg(feature = "blob")]
            DataProvider::Blob(provider) => {
                Ok(DateFormatter::try_new_with_length_with_buffer_provider(
                    provider,
                    _data_locale,
                    _length_date,
                )?)
            }

            #[cfg(feature = "fs")]
            DataProvider::Fs(provider) => {
                Ok(DateFormatter::try_new_with_length_with_buffer_provider(
                    provider,
                    _data_locale,
                    _length_date,
                )?)
            }

            #[allow(unreachable_patterns)]
            _ => Err(FormatterError::NoIcuProvider),
        }
    }

    fn time_formatter(
        &self,
        localiser: &Localiser,
        _data_locale: &DataLocale,
        _length_time: icu_datetime::options::length::Time,
    ) -> Result<TimeFormatter, FormatterError> {
        match localiser.icu_data_provider().data_provider() {
            #[cfg(feature = "icu_compiled_data")]
            DataProvider::Internal => Ok(TimeFormatter::try_new_with_length(
                _data_locale,
                _length_time,
            )?),

            #[cfg(feature = "blob")]
            DataProvider::Blob(provider) => {
                Ok(TimeFormatter::try_new_with_length_with_buffer_provider(
                    provider,
                    _data_locale,
                    _length_time,
                )?)
            }

            #[cfg(feature = "fs")]
            DataProvider::Fs(provider) => {
                Ok(TimeFormatter::try_new_with_length_with_buffer_provider(
                    provider,
                    _data_locale,
                    _length_time,
                )?)
            }

            #[allow(unreachable_patterns)]
            _ => Err(FormatterError::NoIcuProvider),
        }
    }

    fn plural_rules_cardinal(
        &self,
        localiser: &Localiser,
        _data_locale: &DataLocale,
    ) -> Result<PluralRules, FormatterError> {
        match localiser.icu_data_provider().data_provider() {
            #[cfg(feature = "icu_compiled_data")]
            DataProvider::Internal => Ok(PluralRules::try_new_cardinal(_data_locale)?),

            #[cfg(feature = "blob")]
            DataProvider::Blob(provider) => Ok(PluralRules::try_new_cardinal_with_buffer_provider(
                provider,
                _data_locale,
            )?),

            #[cfg(feature = "fs")]
            DataProvider::Fs(provider) => Ok(PluralRules::try_new_cardinal_with_buffer_provider(
                provider,
                _data_locale,
            )?),

            #[allow(unreachable_patterns)]
            _ => Err(FormatterError::NoIcuProvider),
        }
    }

    fn plural_rules_ordinal(
        &self,
        localiser: &Localiser,
        _data_locale: &DataLocale,
    ) -> Result<PluralRules, FormatterError> {
        match localiser.icu_data_provider().data_provider() {
            #[cfg(feature = "icu_compiled_data")]
            DataProvider::Internal => Ok(PluralRules::try_new_ordinal(_data_locale)?),

            #[cfg(feature = "blob")]
            DataProvider::Blob(provider) => Ok(PluralRules::try_new_ordinal_with_buffer_provider(
                provider,
                _data_locale,
            )?),

            #[cfg(feature = "fs")]
            DataProvider::Fs(provider) => Ok(PluralRules::try_new_ordinal_with_buffer_provider(
                provider,
                _data_locale,
            )?),

            #[allow(unreachable_patterns)]
            _ => Err(FormatterError::NoIcuProvider),
        }
    }
}

// Internal structures, enums, etc.

fn part_text(
    pattern: &mut Vec<PatternPart>,
    tree: &Tree,
    index: &usize,
) -> Result<(), FormatterError> {
    #[cfg(feature = "log")]
    trace!("Processing text node.");

    let mut string = String::new();
    for token in tree.tokens(index).unwrap().iter() {
        string.push_str(tree.token(token).string.as_str());
    }
    pattern.push(PatternPart::Text(string));
    Ok(())
}

fn part_pattern(
    pattern: &mut Vec<PatternPart>,
    patterns: &HashMap<String, Vec<PatternPart>>,
    tree: &Tree,
    index: &usize,
    selectors: &mut Vec<HashMap<String, String>>,
    option_selectors: &OptionSelectors,
    icu_language: &RefCount<IcuLanguage>,
) -> Result<(), FormatterError> {
    #[cfg(feature = "log")]
    trace!("Processing pattern node.");

    let children = tree.children(index);
    let mut iterator = children.iter();

    // Identifier - first node
    let Some(placeholder) = iterator.next() else {
        return Err(FormatterError::NoChildren(NodeType::Pattern));
    };
    if tree.node_type(placeholder) != &NodeType::Identifier {
        return Err(FormatterError::NodeNotFound(NodeType::Identifier));
    }
    let placeholder_token = tree.token(&tree.tokens(placeholder).unwrap()[0]);

    // Keyword - second node
    let keyword = match iterator.next() {
        None => {
            // placeholder with no parameters - defaults to string value
            pattern.push(PatternPart::PatternString(
                placeholder_token.string.to_string(),
            ));
            return Ok(());
        }
        Some(keyword) => keyword,
    };
    if tree.node_type(keyword) != &NodeType::Identifier {
        return Err(FormatterError::NodeNotFound(NodeType::Identifier));
    }
    let keyword_token = tree.token(&tree.tokens(keyword).unwrap()[0]);

    // Options and selectors for keywords.
    // TODO: add more options as they become non-experimental.
    if keyword_token.string.as_str() == "decimal" {
        // Currently the option can be repeated, though only final value is used.
        let strings = pattern_selectors(tree, index)?;
        let mut sign: Option<SignDisplay> = None;
        let mut group: Option<options::GroupingStrategy> = None;
        for (key, value) in strings.iter() {
            if key.as_str() == "sign" {
                sign = Some(sign_display(value.as_str())?);
            } else if key.as_str() == "group" {
                group = Some(decimal_grouping_display(value.as_str())?);
            } else {
                return Err(FormatterError::InvalidOption(
                    value.as_str().to_string(),
                    "decimal".to_string(),
                    placeholder_token.string.as_str().to_string(),
                ));
            }
        }
        pattern.push(PatternPart::PatternDecimal {
            placeholder: placeholder_token.string.to_string(),
            sign,
            group,
        });
    } else if keyword_token.string.as_str() == "date_time" {
        // Currently the option can be repeated, though only final value is used.
        let strings = pattern_selectors(tree, index)?;
        let mut length_date: Option<DateLength> = None;
        let mut length_time: Option<TimeLength> = None;
        let mut calendar: Option<IcuLanguage> = None;
        for (key, value) in strings.iter() {
            if key.as_str() == "date" {
                length_date = Some(date_length(value.as_str())?);
            } else if key.as_str() == "time" {
                length_time = Some(time_length(value.as_str())?);
            } else if key.as_str() == "calendar" {
                if !option_selectors.calendars.contains(&value.as_str()) {
                    return Err(FormatterError::InvalidOption(
                        value.as_str().to_string(),
                        "ordinal".to_string(),
                        placeholder_token.string.as_str().to_string(),
                    ));
                }
                let mut new_calendar = "-u-ca-".to_string();
                new_calendar.push_str(value.as_str());
                let mut locale_string = icu_language.to_string();
                match locale_string.find("-u-ca-") {
                    None => {
                        locale_string.push_str(new_calendar.as_str());
                    }
                    Some(tag_position) => {
                        let mut hyphens = locale_string.match_indices('-');
                        while let Some(pair) = hyphens.next() {
                            if pair.0 == tag_position {
                                // There is an experimental advance_by(2) to replace two next()
                                hyphens.next();
                                hyphens.next();
                                match hyphens.next() {
                                    None => {
                                        // The calendar tag is last tag
                                        let old_calendar =
                                            locale_string.get(tag_position..).unwrap();
                                        locale_string = locale_string
                                            .replace(old_calendar, new_calendar.as_str());
                                    }
                                    Some(end) => {
                                        new_calendar.push('-');
                                        let old_calendar =
                                            locale_string.get(tag_position..=end.0).unwrap();
                                        locale_string = locale_string
                                            .replace(old_calendar, new_calendar.as_str());
                                    }
                                }
                                break;
                            }
                        }
                    }
                }
                let calendar_locale = locale_string.parse()?;
                calendar = Some(calendar_locale);
            } else {
                return Err(FormatterError::InvalidOption(
                    value.as_str().to_string(),
                    "date-time".to_string(),
                    placeholder_token.string.as_str().to_string(),
                ));
            }
        }
        pattern.push(PatternPart::PatternDateTime {
            placeholder: placeholder_token.string.to_string(),
            length_date,
            length_time,
            calendar,
        });
    } else if keyword_token.string.as_str() == "ordinal" {
        let strings = pattern_selectors(tree, index)?;
        let mut other = false;
        for (selector, named) in strings.iter() {
            if !option_selectors.valid_plurals.contains(&selector.as_str()) {
                return Err(FormatterError::InvalidSelector(
                    selector.as_str().to_string(),
                    "ordinal".to_string(),
                    placeholder_token.string.as_str().to_string(),
                ));
            }
            if !patterns.contains_key(named) {
                return Err(FormatterError::SelectorNamed(
                    named.as_str().to_string(),
                    selector.as_str().to_string(),
                    placeholder_token.string.as_str().to_string(),
                ));
            }
            if selector.as_str() == "other" {
                other = true;
            }
        }
        if !other {
            return Err(FormatterError::SelectorOther(
                "ordinal".to_string(),
                placeholder_token.string.as_str().to_string(),
            ));
        }
        let len = selectors.len();
        selectors.push(strings);
        pattern.push(PatternPart::PatternComplex {
            placeholder: placeholder_token.string.to_string(),
            complex: ComplexType::Ordinal,
            selectors: len,
        });
    } else if keyword_token.string.as_str() == "plural" {
        let strings = pattern_selectors(tree, index)?;
        let mut other = false;
        for (selector, named) in strings.iter() {
            if !option_selectors.valid_plurals.contains(&selector.as_str()) {
                return Err(FormatterError::InvalidSelector(
                    selector.as_str().to_string(),
                    "plural".to_string(),
                    placeholder_token.string.as_str().to_string(),
                ));
            }
            if !patterns.contains_key(named) {
                return Err(FormatterError::SelectorNamed(
                    named.as_str().to_string(),
                    selector.as_str().to_string(),
                    placeholder_token.string.as_str().to_string(),
                ));
            }
            if selector.as_str() == "other" {
                other = true;
            }
        }
        if !other {
            return Err(FormatterError::SelectorOther(
                "plural".to_string(),
                placeholder_token.string.as_str().to_string(),
            ));
        }
        let len = selectors.len();
        selectors.push(strings);
        pattern.push(PatternPart::PatternComplex {
            placeholder: placeholder_token.string.to_string(),
            complex: ComplexType::Plural,
            selectors: len,
        });
    } else if keyword_token.string.as_str() == "select" {
        let strings = pattern_selectors(tree, index)?;
        for (selector, named) in strings.iter() {
            if !patterns.contains_key(named) {
                return Err(FormatterError::SelectorNamed(
                    named.as_str().to_string(),
                    selector.as_str().to_string(),
                    placeholder_token.string.as_str().to_string(),
                ));
            }
        }
        let len = selectors.len();
        selectors.push(strings);
        pattern.push(PatternPart::PatternComplex {
            placeholder: placeholder_token.string.to_string(),
            complex: ComplexType::Select,
            selectors: len,
        });
    } else {
        return Err(FormatterError::InvalidKeyword(
            keyword_token.string.as_str().to_string(),
            placeholder_token.string.as_str().to_string(),
        ));
    }
    Ok(())
}

// Commands always returns static text
fn part_command(
    pattern: &mut Vec<PatternPart>,
    tree: &Tree,
    index: &usize,
    command_registry: &RefCount<CommandRegistry>,
) -> Result<(), FormatterError> {
    #[cfg(feature = "log")]
    trace!("Processing command node.");

    let mut delay = false;
    let mut parameters = Vec::<PlaceholderValue>::new();
    let children = tree.children(index);
    let mut iterator = children.iter();

    // Identifier - first node
    let Some(command) = iterator.next() else {
        return Err(FormatterError::NoChildren(NodeType::Pattern));
    };
    if tree.node_type(command) != &NodeType::Identifier {
        return Err(FormatterError::NodeNotFound(NodeType::Identifier));
    }
    let command_token = tree.token(&tree.tokens(command).unwrap()[0]);
    parameters.push(PlaceholderValue::String(command_token.string.to_string()));

    // Check if delay command marker `#` is present.
    //peek ahead so not to interfere with while if not present.
    let mut iterator_peeking = iterator.clone();
    let command_next = iterator_peeking.next();
    if command_next.is_some() && tree.node_type(command_next.unwrap()) == &NodeType::NumberSign {
        delay = true;
        iterator = iterator_peeking;
    }

    // Rest can be either Identifier or Text nodes.
    for parameter in iterator {
        if tree.node_type(parameter) == &NodeType::Identifier {
            let identifier_token = tree.token(&tree.tokens(parameter).unwrap()[0]);
            parameters.push(PlaceholderValue::String(
                identifier_token.string.to_string(),
            ));
        } else if tree.node_type(parameter) == &NodeType::Text {
            let mut string = String::new();
            for token in tree.tokens(parameter).unwrap().iter() {
                string.push_str(tree.token(token).string.as_str());
            }
            parameters.push(PlaceholderValue::String(string));
        } else {
            return Err(FormatterError::InvalidNode(NodeType::Command));
        }
    }
    if delay {
        pattern.push(PatternPart::Command {
            strings: parameters,
        });
    } else {
        let function = command_registry.command(&command_token.string)?;
        pattern.push(PatternPart::Text(function(parameters)?));
    }
    Ok(())
}

fn pattern_selectors(
    tree: &Tree,
    index: &usize,
) -> Result<HashMap<String, String>, FormatterError> {
    #[cfg(feature = "log")]
    trace!("Processing pattern selectors.");

    // Work around for inability to pass iterators, thus the iterator needs to be
    // recreated.
    let children = tree.children(index);
    let iterator = children.iter().skip(2);
    let mut pairs = HashMap::<String, String>::new();
    for selector in iterator {
        if tree.node_type(selector) != &NodeType::Selector {
            return Err(FormatterError::NodeNotFound(NodeType::Selector));
        }
        let first = tree.first(selector).unwrap();
        if tree.node_type(first) != &NodeType::Identifier {
            return Err(FormatterError::NodeNotFound(NodeType::Identifier));
        }
        let first_token = tree.token(&tree.tokens(first).unwrap()[0]);
        let last = tree.first(selector).unwrap();
        if tree.node_type(last) != &NodeType::Identifier {
            return Err(FormatterError::NodeNotFound(NodeType::Identifier));
        }
        let last_token = tree.token(&tree.tokens(last).unwrap()[0]);
        pairs.insert(
            first_token.string.to_string(),
            last_token.string.to_string(),
        );
    }
    Ok(pairs)
}

fn plural_category(category: PluralCategory) -> &'static str {
    match category {
        PluralCategory::Zero => "zero",
        PluralCategory::One => "one",
        PluralCategory::Two => "two",
        PluralCategory::Few => "few",
        PluralCategory::Many => "many",
        PluralCategory::Other => "other",
    }
}

fn sign_display(sign: &str) -> Result<SignDisplay, FormatterError> {
    match sign {
        "auto" => Ok(SignDisplay::Auto),
        "never" => Ok(SignDisplay::Never),
        "always" => Ok(SignDisplay::Always),
        "except_zero" => Ok(SignDisplay::ExceptZero),
        "negative" => Ok(SignDisplay::Negative),
        _ => Err(FormatterError::InvalidOptionValue(
            sign.to_string(),
            "sign".to_string(),
            "decimal".to_string(),
        )),
    }
}

fn decimal_grouping_display(group: &str) -> Result<options::GroupingStrategy, FormatterError> {
    match group {
        "auto" => Ok(options::GroupingStrategy::Auto),
        "never" => Ok(options::GroupingStrategy::Never),
        "always" => Ok(options::GroupingStrategy::Always),
        "min2" => Ok(options::GroupingStrategy::Min2),
        _ => Err(FormatterError::InvalidOptionValue(
            group.to_string(),
            "group".to_string(),
            "decimal".to_string(),
        )),
    }
}

fn date_length(len: &str) -> Result<DateLength, FormatterError> {
    match len {
        "full" => Ok(DateLength::Full),
        "long" => Ok(DateLength::Long),
        "medium" => Ok(DateLength::Medium),
        "short" => Ok(DateLength::Short),
        _ => Err(FormatterError::InvalidOptionValue(
            len.to_string(),
            "date".to_string(),
            "date_time".to_string(),
        )),
    }
}

fn time_length(len: &str) -> Result<TimeLength, FormatterError> {
    match len {
        "full" => Ok(TimeLength::Full),
        "long" => Ok(TimeLength::Long),
        "medium" => Ok(TimeLength::Medium),
        "short" => Ok(TimeLength::Short),
        _ => Err(FormatterError::InvalidOptionValue(
            len.to_string(),
            "time".to_string(),
            "date_time".to_string(),
        )),
    }
}

struct OptionSelectors<'a> {
    valid_plurals: Vec<&'a str>,
    calendars: Vec<&'a str>,
}

enum ComplexType {
    Plural,
    Ordinal,
    Select,
}

enum PatternPart {
    Text(String),
    NumberSign(usize),
    PatternString(String),
    PatternDecimal {
        placeholder: String,
        sign: Option<SignDisplay>,
        group: Option<options::GroupingStrategy>,
    },
    PatternDateTime {
        placeholder: String,
        length_date: Option<DateLength>,
        length_time: Option<TimeLength>,
        calendar: Option<IcuLanguage>,
    },
    PatternComplex {
        placeholder: String,
        complex: ComplexType,
        selectors: usize,
    },
    Command {
        strings: Vec<PlaceholderValue>,
    },
}
