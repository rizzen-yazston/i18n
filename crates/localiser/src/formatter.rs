// This file is part of `i18n_localiser-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_localiser-rizzen-yazston` crate.

// Future feature option: language tag wrapping

#![allow(unexpected_cfgs)]

use crate::{CommandRegistry, FormatterError, Localiser, NodeType, Tree};
use fixed_decimal::{FloatPrecision, Signed, UnsignedDecimal};
use i18n_core::{IcuDataProvider, LanguageTagRegistry, PlaceholderValue};
#[allow(unused_imports)]
use i18n_lexer::{IcuData, Token, TokenType};
use icu_calendar::{AnyCalendar, Date, Iso, preferences::CalendarAlgorithm};
#[allow(unused_imports)]
use icu_datetime::{
    DateTimeFormatter, DateTimeFormatterPreferences,
    fieldsets::{
        self,
        builder::{BuilderError, DateFields, FieldSetBuilder, ZoneStyle},
        enums::CompositeFieldSet,
    },
    options::{Alignment, Length, SubsecondDigits, TimePrecision, YearStyle},
    preferences::HourCycle,
};
#[allow(unused_imports)]
use icu_decimal::{
    DecimalFormatter, DecimalFormatterPreferences,
    options::{DecimalFormatterOptions, GroupingStrategy},
    preferences::NumberingSystem,
};
use icu_locale::extensions::unicode::Value;
use icu_plurals::{PluralCategory, PluralRules, PluralRulesPreferences};
use icu_time::{
    DateTime, Time, TimeZoneInfo, ZonedDateTime,
    zone::models::{AtTime, Base},
};

#[cfg(not(feature = "icu_locale_extend"))]
use icu_locale::LanguageIdentifier as IcuLanguage;

#[cfg(feature = "icu_locale_extend")]
use icu_locale::Locale as IcuLanguage;

#[cfg(feature = "experimental")]
#[allow(unused_imports)]
use icu_experimental::duration::{
    DurationFormatter, DurationFormatterPreferences, ValidatedDurationFormatterOptions,
    options::{
        DayStyle, DurationFormatterOptions, FieldDisplay, FractionalDigits, HourStyle,
        MicroSecondStyle, MilliSecondStyle, MinuteStyle, MonthStyle, NanoSecondStyle, SecondStyle,
        WeekStyle, YearStyle as DurationYearStyle,
    },
};

#[cfg(feature = "log")]
use log::{debug, trace};

use std::collections::HashMap;

#[cfg(not(feature = "sync"))]
use std::rc::Rc as RefCount;

#[cfg(feature = "sync")]
#[cfg(target_has_atomic = "ptr")]
use std::sync::Arc as RefCount;

/// The `Formatter` is the formatter state created by parsing a pattern string
/// and is used to create localised strings for the provided placeholder values.
#[derive(Clone)]
pub struct Formatter {
    constants: RefCount<FormatterConstants>,
    preferences: RefCount<FormatterPreferences>,
    icu_data_provider: RefCount<IcuDataProvider>,
    command_registry: RefCount<CommandRegistry>,
    icu_language: RefCount<IcuLanguage>,
    patterns: HashMap<String, Vec<MessageFragment>>,
    numbers: Vec<String>, // Localised number strings for error reporting.
    selectors: Vec<HashMap<String, String>>,
}

impl Formatter {
    /// Creates a `Formatter` for a language string using parsing results. During
    /// the creation of the formatter for the supplied string, the semantic analyse
    /// is done.
    #[allow(clippy::too_many_arguments)]
    pub fn try_new(
        constants: &RefCount<FormatterConstants>,
        preferences: &RefCount<FormatterPreferences>,
        grammar: &str,
        icu_data: &RefCount<IcuData>,
        icu_data_provider: &RefCount<IcuDataProvider>,
        language_registry: &RefCount<LanguageTagRegistry>,
        command_registry: &RefCount<CommandRegistry>,
        message: &str,
        language_tag: &RefCount<String>,
    ) -> Result<Formatter, FormatterError> {
        #[cfg(feature = "log")]
        debug!(
            "Creating formatter for language tag '{}'",
            language_tag.as_str()
        );

        #[cfg(feature = "log")]
        trace!("String: {}", message);

        let tree = Tree::try_new(message, grammar, icu_data)?;

        #[cfg(feature = "log")]
        trace!("Resulting Tree: {:?}", tree);

        if !tree.has_grammar() {
            return Err(FormatterError::NoGrammar);
        }
        let icu_language = language_registry.icu_language(language_tag)?;
        let mut patterns = HashMap::<String, Vec<MessageFragment>>::new();
        patterns.insert("_".to_string(), Vec::<MessageFragment>::new());
        let mut numbers = Vec::<String>::new();
        let mut selectors = Vec::<HashMap<String, String>>::new();
        if tree.node_type(&0) != &NodeType::Root {
            return Err(FormatterError::InvalidRoot);
        }

        // Process substrings first if present.
        // Root has String and optional NamedGroup.
        let root_children = tree.children(&0);
        if root_children.len() > 1 {
            #[cfg(feature = "log")]
            trace!("Processing NamedGroup.");

            let named_strings = tree.children(&root_children[1]);
            for named in named_strings.iter() {
                // Every child is a NamedString.
                let mut pattern = Vec::<MessageFragment>::new();

                // Get NamedString identifier and check it is not already present.
                let identifier = tree.first(named).unwrap();

                // Two children: Identifier, String.
                let identifier_token = tree.token(&tree.tokens(identifier).unwrap()[0]);
                if patterns.contains_key(identifier_token.string.as_str()) {
                    return Err(FormatterError::NamedStringIdentifier(
                        identifier_token.string.as_str().to_string(),
                    ));
                }

                // Got NamedString identifier.
                let string = tree.last(named).unwrap();
                let children = tree.children(string);
                for child in children.iter() {
                    let node_type = tree.node_type(child);
                    if node_type == &NodeType::Text {
                        parse_text(&mut pattern, &tree, child)?;
                    } else if node_type == &NodeType::NumberSign {
                        let len = numbers.len();
                        numbers.push(String::new());
                        pattern.push(MessageFragment::NumberSign(len));
                    } else if node_type == &NodeType::Pattern {
                        parse_message(
                            &mut pattern,
                            &patterns,
                            &tree,
                            child,
                            &mut selectors,
                            &icu_language,
                            preferences,
                        )?;
                    } else if node_type == &NodeType::Command {
                        parse_command(&mut pattern, &tree, child, command_registry)?;
                    } else {
                        // Should never reach, tree comes from Lexer.
                        return Err(FormatterError::InvalidNode(NodeType::String));
                    }
                }
                patterns.insert(identifier_token.string.as_str().to_string(), pattern);
            }
        };

        // Now process main string.
        #[cfg(feature = "log")]
        trace!("Processing main string");

        let mut pattern = Vec::<MessageFragment>::new();
        let children = tree.children(&root_children[0]);
        for child in children.iter() {
            if tree.node_type(child) == &NodeType::Text {
                parse_text(&mut pattern, &tree, child)?;
            } else if tree.node_type(child) == &NodeType::Pattern {
                parse_message(
                    &mut pattern,
                    &patterns,
                    &tree,
                    child,
                    &mut selectors,
                    &icu_language,
                    preferences,
                )?;
            } else if tree.node_type(child) == &NodeType::Command {
                parse_command(&mut pattern, &tree, child, command_registry)?;
            } else {
                // Should never reach, tree comes from Lexer.
                return Err(FormatterError::InvalidNode(NodeType::String));
            }
        }
        patterns.insert("_".to_string(), pattern);
        Ok(Formatter {
            constants: RefCount::clone(constants),
            preferences: RefCount::clone(preferences),
            icu_data_provider: RefCount::clone(icu_data_provider),
            command_registry: RefCount::clone(command_registry),
            icu_language,
            patterns,
            numbers,
            selectors,
        })
    }

    /// Creates a `Formatter` for a language string using parsing results. During
    /// the creation of the formatter for the supplied string, the semantic analyse
    /// is done. Differs from `try_new()` in that the `Formatter` will use the
    /// default values of the localiser.
    pub fn try_new_with_localiser(
        localiser: &Localiser,
        message: &str,
        language_tag: &RefCount<String>,
    ) -> Result<Formatter, FormatterError> {
        Formatter::try_new(
            localiser.formatter_constants(),
            localiser.formatter_preferences(),
            localiser.grammar(),
            localiser.icu_data(),
            localiser.icu_data_provider(),
            localiser.language_tag_registry(),
            localiser.command_registry(),
            message,
            language_tag,
        )
    }

    /// Format the language string with supplied values as
    /// [`HashMap`]`<`[`String`]`, `[`PlaceholderValue`]`>`.
    pub fn format(
        &mut self,
        values: &HashMap<String, PlaceholderValue>,
    ) -> Result<String, FormatterError> {
        let pattern_string = self.format_pattern(values, "_")?;
        Ok(pattern_string)
    }

    // Internal methods

    fn part_ref(&self, string: &str, index: &usize) -> Option<&MessageFragment> {
        if let Some(pattern) = self.patterns.get(string)
            && let Some(part) = pattern.get(*index)
        {
            return Some(part);
        }
        None
    }

    fn format_pattern(
        &mut self,
        values: &HashMap<String, PlaceholderValue>,
        named: &str,
    ) -> Result<String, FormatterError> {
        let mut string = String::new();
        let mut _len = 0usize;
        {
            let Some(pattern) = self.patterns.get(named) else {
                return Err(FormatterError::FragmentNamed(named.to_string()));
            };
            _len = pattern.len();
        }
        let mut i = 0usize;
        while i < _len {
            let Some(part) = self.part_ref(named, &i) else {
                return Err(FormatterError::MessageFragment(named.to_string(), i));
            };
            match part {
                MessageFragment::Text(text) => {
                    #[cfg(feature = "log")]
                    trace!("Formatting MessageFragment::Text");

                    string.push_str(text.as_str());
                }
                MessageFragment::PatternString(placeholder) => {
                    #[cfg(feature = "log")]
                    trace!("Formatting MessageFragment::PatternString");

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
                MessageFragment::PatternDecimal {
                    placeholder,
                    #[allow(unused_variables)]
                    preferences,
                    #[allow(unused_variables)]
                    options,
                } => {
                    #[cfg(feature = "log")]
                    trace!("Formatting MessageFragment::PatternDecimal");

                    let Some(value) = values.get(placeholder) else {
                        return Err(FormatterError::PlaceholderValue(
                            "PatternDecimal".to_string(),
                            placeholder.to_string(),
                        ));
                    };
                    #[allow(unused_variables)]
                    let decimal = match value {
                        PlaceholderValue::Decimal(value) => value.clone(),
                        PlaceholderValue::Unsigned(value) => Signed::from(*value),
                        PlaceholderValue::Integer(value) => Signed::from(*value),
                        PlaceholderValue::Float(value) => Signed::try_from_f64(
                            *value,
                            if let Some(precision) = self.preferences.decimal {
                                precision
                            } else {
                                FloatPrecision::RoundTrip
                            },
                        )?,
                        _ => {
                            return Err(FormatterError::InvalidValue("PatternDecimal".to_string()));
                        }
                    };
                    #[allow(unused_variables)]
                    let formatted: String = match self.icu_data_provider.as_ref() {
                        #[cfg(feature = "icu_compiled_data")]
                        IcuDataProvider::Internal => {
                            DecimalFormatter::try_new(*preferences, *options)?
                                .format(&decimal)
                                .to_string()
                        }

                        #[cfg(feature = "icu_buffer")]
                        IcuDataProvider::Buffer(provider) => {
                            DecimalFormatter::try_new_with_buffer_provider(
                                provider,
                                *preferences,
                                *options,
                            )?
                            .format(&decimal)
                            .to_string()
                        }

                        #[cfg(all(
                            feature = "icu_data_fallback",
                            feature = "icu_buffer",
                            feature = "icu_compiled_data"
                        ))]
                        IcuDataProvider::BufferInternal(provider) => {
                            match DecimalFormatter::try_new_with_buffer_provider(
                                provider,
                                *preferences,
                                *options,
                            ) {
                                Ok(value) => value,
                                Err(_) => DecimalFormatter::try_new(*preferences, *options)?,
                            }
                            .format(&decimal)
                            .to_string()
                        }

                        #[allow(unreachable_patterns)]
                        _ => return Err(FormatterError::NoIcuProvider),
                    };

                    #[allow(unreachable_code)]
                    string.push_str(formatted.as_str());
                }
                MessageFragment::PatternDateTime {
                    placeholder,
                    #[allow(unused_variables)]
                    composite,
                    #[allow(unused_variables)]
                    preferences,
                } => {
                    #[cfg(feature = "log")]
                    trace!("Formatting MessageFragment::PatternDateTime");

                    let Some(value) = values.get(placeholder) else {
                        return Err(FormatterError::PlaceholderValue(
                            "PatternDateTime".to_string(),
                            placeholder.to_string(),
                        ));
                    };

                    // Convert all accepted types to zoned date( AnyCalender) time type.
                    #[allow(unused_variables)]
                    let zoned_date_time_any = match value {
                        PlaceholderValue::ZonedDateTime(value) => value.clone(),
                        PlaceholderValue::DateTime(value) => ZonedDateTime {
                            date: value.date.clone(),
                            time: value.time,
                            zone: if let Some(option) = self.preferences.missing_zone {
                                option
                            } else {
                                self.constants.zone
                            },
                        },
                        PlaceholderValue::Date(value) => ZonedDateTime {
                            date: value.clone(),
                            time: if let Some(option) = self.preferences.missing_time {
                                option
                            } else {
                                self.constants.time
                            },
                            zone: if let Some(option) = self.preferences.missing_zone {
                                option
                            } else {
                                self.constants.zone
                            },
                        },
                        PlaceholderValue::Time(value) => ZonedDateTime {
                            date: if let Some(option) = self.preferences.missing_date.clone() {
                                option
                            } else {
                                self.constants.date_iso.to_any()
                            },
                            time: *value,
                            zone: if let Some(option) = self.preferences.missing_zone {
                                option
                            } else {
                                self.constants.zone
                            },
                        },
                        PlaceholderValue::ZonedDateTimeOptional(date, time, zone) => {
                            ZonedDateTime {
                                date: if let Some(option) = date {
                                    option.clone()
                                } else if let Some(pref) = self.preferences.missing_date.clone() {
                                    pref
                                } else {
                                    self.constants.date_iso.to_any()
                                },
                                time: if let Some(option) = time {
                                    *option
                                } else if let Some(pref) = self.preferences.missing_time {
                                    pref
                                } else {
                                    self.constants.time
                                },
                                zone: if let Some(option) = zone {
                                    *option
                                } else if let Some(pref) = self.preferences.missing_zone {
                                    pref
                                } else {
                                    self.constants.zone
                                },
                            }
                        }
                        _ => {
                            return Err(FormatterError::InvalidValue(
                                "PatternDateTime".to_string(),
                            ));
                        }
                    };
                    #[allow(unused_variables)]
                    let formatted: String = match self.icu_data_provider.as_ref() {
                        #[cfg(feature = "icu_compiled_data")]
                        IcuDataProvider::Internal => {
                            DateTimeFormatter::try_new(*preferences, *composite)?
                                .format(&zoned_date_time_any)
                                .to_string()
                        }

                        #[cfg(feature = "icu_buffer")]
                        IcuDataProvider::Buffer(provider) => {
                            DateTimeFormatter::try_new_with_buffer_provider(
                                provider,
                                *preferences,
                                *composite,
                            )?
                            .format(&zoned_date_time_any)
                            .to_string()
                        }

                        #[cfg(all(
                            feature = "icu_data_fallback",
                            feature = "icu_buffer",
                            feature = "icu_compiled_data"
                        ))]
                        IcuDataProvider::BufferInternal(provider) => {
                            match DateTimeFormatter::try_new_with_buffer_provider(
                                provider,
                                *preferences,
                                *composite,
                            ) {
                                Ok(value) => value,
                                Err(_) => DateTimeFormatter::try_new(*preferences, *composite)?,
                            }
                            .format(&zoned_date_time_any)
                            .to_string()
                        }

                        #[allow(unreachable_patterns)]
                        _ => return Err(FormatterError::NoIcuProvider),
                    };

                    #[allow(unreachable_code)]
                    string.push_str(formatted.as_str());
                }

                #[cfg(feature = "experimental")]
                MessageFragment::PatternDuration {
                    placeholder,
                    #[allow(unused_variables)]
                    preferences,
                    #[allow(unused_variables)]
                    options,
                } => {
                    #[cfg(feature = "log")]
                    trace!("Formatting MessageFragment::PatternDuration");

                    let Some(value) = values.get(placeholder) else {
                        return Err(FormatterError::PlaceholderValue(
                            "PatternDuration".to_string(),
                            placeholder.to_string(),
                        ));
                    };
                    #[allow(unused_variables)]
                    let duration = match value {
                        PlaceholderValue::Duration(value) => value.clone(),
                        _ => {
                            return Err(FormatterError::InvalidValue(
                                "PatternDuration".to_string(),
                            ));
                        }
                    };
                    #[allow(unused_variables)]
                    let formatted: String = match self.icu_data_provider.as_ref() {
                        #[cfg(feature = "icu_compiled_data")]
                        IcuDataProvider::Internal => DurationFormatter::try_new(
                            *preferences,
                            ValidatedDurationFormatterOptions::validate(*options)?,
                        )?
                        .format(&duration)
                        .to_string(),

                        #[cfg(feature = "icu_buffer")]
                        IcuDataProvider::Buffer(provider) => {
                            DurationFormatter::try_new_with_buffer_provider(
                                provider,
                                *preferences,
                                ValidatedDurationFormatterOptions::validate(*options)?,
                            )?
                            .format(&duration)
                            .to_string()
                        }

                        #[cfg(all(
                            feature = "icu_data_fallback",
                            feature = "icu_buffer",
                            feature = "icu_compiled_data"
                        ))]
                        IcuDataProvider::BufferInternal(provider) => {
                            match DurationFormatter::try_new_with_buffer_provider(
                                provider,
                                *preferences,
                                ValidatedDurationFormatterOptions::validate(*options)?,
                            ) {
                                Ok(value) => value,
                                Err(_) => DurationFormatter::try_new(
                                    *preferences,
                                    ValidatedDurationFormatterOptions::validate(*options)?,
                                )?,
                            }
                            .format(&duration)
                            .to_string()
                        }

                        #[allow(unreachable_patterns)]
                        _ => return Err(FormatterError::NoIcuProvider),
                    };

                    #[allow(unreachable_code)]
                    string.push_str(formatted.as_str());
                }

                MessageFragment::PatternComplex {
                    placeholder,
                    complex,
                    selectors,
                } => {
                    #[cfg(feature = "log")]
                    trace!("Formatting MessageFragment::PatternComplex");

                    let Some(value) = values.get(placeholder) else {
                        return Err(FormatterError::PlaceholderValue(
                            "PatternComplex".to_string(),
                            placeholder.to_string(),
                        ));
                    };
                    let selectors_index = selectors;
                    match complex {
                        ComplexType::Plural => {
                            let plurals = self.plural_rules_cardinal()?;
                            let decimal = match value {
                                PlaceholderValue::Unsigned(value) => Signed::from(*value),
                                PlaceholderValue::Integer(value) => Signed::from(*value),
                                PlaceholderValue::Float(value) => Signed::try_from_f64(
                                    *value,
                                    if let Some(precision) = self.preferences.decimal {
                                        precision
                                    } else {
                                        FloatPrecision::RoundTrip
                                    },
                                )?,
                                _ => {
                                    return Err(FormatterError::InvalidValue(
                                        "PatternPlural".to_string(),
                                    ));
                                }
                            };
                            self.find_number_sign(
                                values,
                                &mut string,
                                decimal,
                                plurals,
                                *selectors_index,
                            )?;
                        }
                        ComplexType::Ordinal => {
                            // Only positive integers and zero are allowed.
                            let plurals = self.plural_rules_ordinal()?;
                            let decimal = match value {
                                PlaceholderValue::Unsigned(value) => Signed::from(*value),
                                _ => {
                                    return Err(FormatterError::InvalidValue(
                                        "PatternOrdinal".to_string(),
                                    ));
                                }
                            };
                            self.find_number_sign(
                                values,
                                &mut string,
                                decimal,
                                plurals,
                                *selectors_index,
                            )?;
                        }
                        ComplexType::Select => {
                            match value {
                                PlaceholderValue::String(value) => {
                                    self.select(values, &mut string, value, *selectors_index)?;
                                }
                                PlaceholderValue::TaggedString(value) => {
                                    // LanguageTag is not used, and TaggedString is just treated as
                                    // String for the selector
                                    self.select(
                                        values,
                                        &mut string,
                                        value.as_string(),
                                        *selectors_index,
                                    )?;
                                }
                                PlaceholderValue::Localised(localised, _) => {
                                    // LanguageTag is not used, and TaggedString is just treated as
                                    // String for the selector
                                    self.select(values, &mut string, localised, *selectors_index)?;
                                }
                                _ => {
                                    return Err(FormatterError::InvalidValue(
                                        "PatternSelect".to_string(),
                                    ));
                                }
                            }
                        }
                    }
                }
                MessageFragment::NumberSign(index) => {
                    #[cfg(feature = "log")]
                    trace!("Formatting MessageFragment::NumberSign");

                    let Some(number_string) = self.numbers.get(*index) else {
                        return Err(FormatterError::NumberSignString(*index));
                    };
                    string.push_str(number_string.as_str());
                }
                MessageFragment::Command { strings } => {
                    #[cfg(feature = "log")]
                    trace!("Formatting MessageFragment::Command");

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
                    let function = self.command_registry.command(command)?;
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
        #[allow(unused_variables)] values: &HashMap<String, PlaceholderValue>,
        #[allow(unused_variables)] string: &mut String,
        decimal: Signed<UnsignedDecimal>,
        plurals: PluralRules,
        #[allow(unused_variables)] selectors_index: usize,
    ) -> Result<(), FormatterError> {
        let mut _named = String::new();
        #[allow(unused_variables)]
        let category = format!("{:?}", plurals.category_for(&decimal));

        // Get localised string representation of the supplied number for error reporting.
        #[allow(unused_variables)]
        let preferences: DecimalFormatterPreferences = self.icu_language.as_ref().into();
        #[allow(unused_variables)]
        let options = DecimalFormatterOptions::default();
        #[allow(unused_variables)]
        let number_string = match self.icu_data_provider.as_ref() {
            #[cfg(feature = "icu_compiled_data")]
            IcuDataProvider::Internal => DecimalFormatter::try_new(preferences, options)?
                .format(&decimal)
                .to_string(),

            #[cfg(feature = "icu_buffer")]
            IcuDataProvider::Buffer(provider) => {
                DecimalFormatter::try_new_with_buffer_provider(provider, preferences, options)?
                    .format(&decimal)
                    .to_string()
            }

            #[cfg(all(
                feature = "icu_data_fallback",
                feature = "icu_buffer",
                feature = "icu_compiled_data"
            ))]
            IcuDataProvider::BufferInternal(provider) => {
                match DecimalFormatter::try_new_with_buffer_provider(provider, preferences, options)
                {
                    Ok(value) => value,
                    Err(_) => DecimalFormatter::try_new(preferences, options)?,
                }
                .format(&decimal)
                .to_string()
            }

            #[allow(unreachable_patterns)]
            _ => return Err(FormatterError::NoIcuProvider),
        };

        // Get the named string, and locate number signs to update the string.
        #[allow(unreachable_code)]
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
                    return Err(FormatterError::FragmentNamed(_named));
                };
                _len = pattern.len();
            }
            let mut i = 0usize;
            while i < _len {
                let mut _part: Option<&MessageFragment> = None;
                {
                    let Some(part) = self.part_ref(&_named, &i) else {
                        return Err(FormatterError::MessageFragment(_named, i));
                    };
                    _part = Some(part);
                }
                if let MessageFragment::NumberSign(index) = _part.unwrap() {
                    self.update_number_part(*index, &number_string)?
                }
                i += 1;
            }
        }
        let part_string = self.format_pattern(values, &_named)?;
        string.push_str(part_string.as_str());
        Ok(())
    }

    fn select(
        &mut self,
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
        let part_string = self.format_pattern(values, &named.to_string())?;
        string.push_str(part_string.as_str());
        Ok(())
    }

    // Update the numbers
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

    fn plural_rules_cardinal(&self) -> Result<PluralRules, FormatterError> {
        #[allow(unused_variables)]
        let preferences: PluralRulesPreferences = self.icu_language.as_ref().into();
        match self.icu_data_provider.as_ref() {
            #[cfg(feature = "icu_compiled_data")]
            IcuDataProvider::Internal => Ok(PluralRules::try_new_cardinal(preferences)?),

            #[cfg(feature = "icu_buffer")]
            IcuDataProvider::Buffer(provider) => Ok(
                PluralRules::try_new_cardinal_with_buffer_provider(provider, preferences)?,
            ),

            #[cfg(all(
                feature = "icu_data_fallback",
                feature = "icu_buffer",
                feature = "icu_compiled_data"
            ))]
            IcuDataProvider::BufferInternal(provider) => Ok(
                match PluralRules::try_new_cardinal_with_buffer_provider(provider, preferences) {
                    Ok(value) => value,
                    Err(_) => PluralRules::try_new_cardinal(preferences)?,
                },
            ),

            #[allow(unreachable_patterns)]
            _ => Err(FormatterError::NoIcuProvider),
        }
    }

    fn plural_rules_ordinal(&self) -> Result<PluralRules, FormatterError> {
        #[allow(unused_variables)]
        let preferences: PluralRulesPreferences = self.icu_language.as_ref().into();
        match self.icu_data_provider.as_ref() {
            #[cfg(feature = "icu_compiled_data")]
            IcuDataProvider::Internal => Ok(PluralRules::try_new_ordinal(preferences)?),

            #[cfg(feature = "icu_buffer")]
            IcuDataProvider::Buffer(provider) => Ok(
                PluralRules::try_new_ordinal_with_buffer_provider(provider, preferences)?,
            ),

            #[cfg(all(
                feature = "icu_data_fallback",
                feature = "icu_buffer",
                feature = "icu_compiled_data"
            ))]
            IcuDataProvider::BufferInternal(provider) => Ok(
                match PluralRules::try_new_ordinal_with_buffer_provider(provider, preferences) {
                    Ok(value) => value,
                    Err(_) => PluralRules::try_new_ordinal(preferences)?,
                },
            ),

            #[allow(unreachable_patterns)]
            _ => Err(FormatterError::NoIcuProvider),
        }
    }
}

/// Constants used for all formatters.
///
/// These constants are used when placeholder values are missing date, time or
/// time zone components that are required by the pattern in the message.
///
/// Unable to create `const`s for these constants, thus these are placed in a
/// struct, that itself is placed within a `Rc` or `Arc`.
pub struct FormatterConstants {
    /// The ISO date to use for missing date values.
    pub date_iso: Date<Iso>,

    /// The time to use for missing time values.
    pub time: Time,

    /// The time zone to use for missing time zone values.
    pub zone: TimeZoneInfo<AtTime>,
}

impl FormatterConstants {
    /// Create an instance of formatter constants.
    ///
    /// The `date` constant is `0001-01-01`.
    /// The `time` constant is `00:00:00.0`.
    /// The `zone` constant is `00:00 UTC`.
    pub fn new() -> Self {
        let date_iso = Date::try_from_str("0001-01-01", Iso).ok().unwrap();
        let time = Time::start_of_day();
        let zone = TimeZoneInfo::<Base>::unknown().at_date_time(DateTime {
            date: date_iso,
            time,
        });
        FormatterConstants {
            zone,
            date_iso,
            time,
        }
    }
}

impl Default for FormatterConstants {
    fn default() -> Self {
        Self::new()
    }
}

/// A bag of various preferences, where one can individually set values to
/// override the formatter's defaults.
///
/// A value of `None` indicates to use the formatter default value; else
/// `Some(...)` indicates to use the supplied value to override the default
/// value.
///
/// Display the specified fields for dates, times, duration, and decimal digits.
#[derive(Default)]
pub struct FormatterPreferences {
    /// The set of date fields, such as “year and month” or “weekday”.
    ///
    /// If `None`, will not display a date.
    pub date_fields: Option<DateFields>,

    /// The precision to display the time of day.
    ///
    /// If `None`, will not be display a time.
    pub time_precision: Option<TimePrecision>,

    /// The length of a formatted date/time string. Currently affects the month
    /// and week fields.
    ///
    /// If `None`, defaults to [`Length::Medium`].
    pub length: Option<Length>,

    #[allow(unused)] // Future option, remove once ICU4X implements extra length field.
    /// Optionally override the locale's default week style.
    ///
    /// Note: Currently the week style uses the month style. In the future ICU4X
    ///   will have a separate style field for the week. Specifying the week style
    ///   does nothing.
    pub length_week: Option<Length>,

    /// The style to display the time zone.
    ///
    /// If `None`, will not be display a time zone.
    pub zone_style: Option<ZoneStyle>,

    /// The alignment context, such as when displaying dates in a table.
    ///
    /// This option may be specified only if the field set can honor it.
    pub alignment: Option<Alignment>,

    /// How to display the year and era.
    ///
    /// This option may be specified only if the year is included in [`Self::date_fields`].
    pub year_style: Option<YearStyle>,

    /// Optionally override the [`FormatterConstants::date_iso`].
    pub missing_date: Option<Date<AnyCalendar>>,

    /// Optionally override the [`FormatterConstants::time`].
    pub missing_time: Option<Time>,

    /// Optionally override the [`FormatterConstants::zone`].
    pub missing_zone: Option<TimeZoneInfo<AtTime>>,

    /// When to render grouping separators.
    ///
    /// If `None`, will use [`GroupingStrategy::Auto`].
    pub decimal: Option<FloatPrecision>,
}

//
// ----- Internal structures, enums, etc.
//

fn parse_text(
    pattern: &mut Vec<MessageFragment>,
    tree: &Tree,
    index: &usize,
) -> Result<(), FormatterError> {
    #[cfg(feature = "log")]
    trace!("Processing text node.");

    let mut string = String::new();
    for token in tree.tokens(index).unwrap().iter() {
        string.push_str(tree.token(token).string.as_str());
    }
    pattern.push(MessageFragment::Text(string));
    Ok(())
}

fn parse_message(
    pattern: &mut Vec<MessageFragment>,
    patterns: &HashMap<String, Vec<MessageFragment>>,
    tree: &Tree,
    index: &usize,
    selectors: &mut Vec<HashMap<String, String>>,
    //option_selectors: &OptionSelectors,
    icu_language: &RefCount<IcuLanguage>,
    defaults: &FormatterPreferences,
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
    let placeholder_token = &tree.token(&tree.tokens(placeholder).unwrap()[0]).string;

    // Keyword - second node
    let keyword = match iterator.next() {
        None => {
            // placeholder with no parameters - defaults to string value
            pattern.push(MessageFragment::PatternString(
                placeholder_token.to_string(),
            ));
            return Ok(());
        }
        Some(keyword) => keyword,
    };
    if tree.node_type(keyword) != &NodeType::Identifier {
        return Err(FormatterError::NodeNotFound(NodeType::Identifier));
    }
    let keyword_token = &tree.token(&tree.tokens(keyword).unwrap()[0]).string;

    // Options and selectors for keywords.
    // TODO: add more options as they become non-experimental.
    if keyword_token.as_str() == "decimal" {
        let strings = pattern_selectors(tree, index, true, keyword_token, placeholder_token)?;

        let mut preferences: DecimalFormatterPreferences = icu_language.as_ref().into();
        let mut options = DecimalFormatterOptions::default();
        for (key, value) in strings.iter() {
            match key.as_str() {
                "numbers" => {
                    preferences.numbering_system = Some(
                        match NumberingSystem::try_from(Value::try_from_str(value)?) {
                            Ok(value) => value,
                            Err(_) => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "numbers".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        },
                    );
                }
                "group" => {
                    options.grouping_strategy = match value.as_str() {
                        "auto" => Some(GroupingStrategy::Auto),
                        "never" => Some(GroupingStrategy::Never),
                        "always" => Some(GroupingStrategy::Always),
                        "min2" => Some(GroupingStrategy::Min2),
                        _ => {
                            return Err(FormatterError::InvalidOptionValue(
                                value.to_string(),
                                "group".to_string(),
                                "decimal".to_string(),
                            ));
                        }
                    };
                }
                _ => {
                    return Err(FormatterError::InvalidOption(
                        key.to_string(),
                        keyword_token.to_string(),
                        placeholder_token.to_string(),
                    ));
                }
            }
        }
        pattern.push(MessageFragment::PatternDecimal {
            placeholder: placeholder_token.to_string(),
            preferences,
            options,
        });
    } else if keyword_token.as_str() == "date_time" {
        let strings = pattern_selectors(tree, index, true, keyword_token, placeholder_token)?;
        let mut field_set_builder = FieldSetBuilder::new();
        let mut date = true;
        let mut time = true;
        let mut zone = false;
        let mut preferences: DateTimeFormatterPreferences = icu_language.as_ref().into();
        for (key, value) in strings.iter() {
            match key.as_str() {
                "length" => {
                    field_set_builder.length =
                        Some(parse_length(value, "length", placeholder_token)?)
                }
                "length_week" => {
                    // Do nothing until ICU4X supports different week length
                }
                "date" => {
                    field_set_builder.date_fields = match value.as_str() {
                        "none" => {
                            date = false;
                            None
                        }
                        "y" => Some(DateFields::Y),
                        "ym" => Some(DateFields::YM),
                        "ymd" => Some(DateFields::YMD),
                        "ymde" => Some(DateFields::YMDE),
                        "m" => Some(DateFields::M),
                        "md" => Some(DateFields::MD),
                        "mde" => Some(DateFields::MDE),
                        "d" => Some(DateFields::D),
                        "de" => Some(DateFields::DE),
                        "e" => Some(DateFields::E),
                        _ => {
                            return Err(FormatterError::InvalidOptionValue(
                                value.to_string(),
                                "date".to_string(),
                                placeholder_token.to_string(),
                            ));
                        }
                    };
                }
                "time" => {
                    field_set_builder.time_precision = match value.as_str() {
                        "none" => {
                            time = false;
                            None
                        }
                        "h" => Some(TimePrecision::Hour),
                        "hm" => Some(TimePrecision::Minute),
                        "hM" => Some(TimePrecision::MinuteOptional),
                        "hms" => Some(TimePrecision::Second),
                        "hms1" => Some(TimePrecision::Subsecond(SubsecondDigits::S1)),
                        "hms2" => Some(TimePrecision::Subsecond(SubsecondDigits::S2)),
                        "hms3" => Some(TimePrecision::Subsecond(SubsecondDigits::S3)),
                        "hms4" => Some(TimePrecision::Subsecond(SubsecondDigits::S4)),
                        "hms5" => Some(TimePrecision::Subsecond(SubsecondDigits::S5)),
                        "hms6" => Some(TimePrecision::Subsecond(SubsecondDigits::S6)),
                        "hms7" => Some(TimePrecision::Subsecond(SubsecondDigits::S7)),
                        "hms8" => Some(TimePrecision::Subsecond(SubsecondDigits::S8)),
                        "hms9" => Some(TimePrecision::Subsecond(SubsecondDigits::S9)),
                        _ => {
                            return Err(FormatterError::InvalidOptionValue(
                                value.to_string(),
                                "time".to_string(),
                                placeholder_token.to_string(),
                            ));
                        }
                    };
                }
                "zone" => {
                    field_set_builder.zone_style = match value.as_str() {
                        "none" => None,
                        "specific_long" => {
                            zone = true;
                            Some(ZoneStyle::SpecificLong)
                        }
                        "specific_short" => {
                            zone = true;
                            Some(ZoneStyle::SpecificShort)
                        }
                        "offset_long" => {
                            zone = true;
                            Some(ZoneStyle::LocalizedOffsetLong)
                        }
                        "offset_short" => {
                            zone = true;
                            Some(ZoneStyle::LocalizedOffsetShort)
                        }
                        "generic_long" => {
                            zone = true;
                            Some(ZoneStyle::GenericLong)
                        }
                        "generic_short" => {
                            zone = true;
                            Some(ZoneStyle::GenericShort)
                        }
                        "location" => {
                            zone = true;
                            Some(ZoneStyle::Location)
                        }
                        "exemplar_city" => {
                            zone = true;
                            Some(ZoneStyle::ExemplarCity)
                        }
                        _ => {
                            return Err(FormatterError::InvalidOptionValue(
                                value.to_string(),
                                "zone".to_string(),
                                placeholder_token.to_string(),
                            ));
                        }
                    }
                }
                "alignment" => {
                    field_set_builder.alignment = match value.as_str() {
                        "auto" => Some(Alignment::Auto),
                        "column" => Some(Alignment::Column),
                        _ => {
                            return Err(FormatterError::InvalidOptionValue(
                                value.to_string(),
                                "alignment".to_string(),
                                placeholder_token.to_string(),
                            ));
                        }
                    }
                }
                "year" => {
                    field_set_builder.year_style = match value.as_str() {
                        "auto" => Some(YearStyle::Auto),
                        "full" => Some(YearStyle::Full),
                        "with_era" => Some(YearStyle::WithEra),
                        _ => {
                            return Err(FormatterError::InvalidOptionValue(
                                value.to_string(),
                                "year".to_string(),
                                placeholder_token.to_string(),
                            ));
                        }
                    }
                }
                "numbers" => {
                    preferences.numbering_system = Some(
                        match NumberingSystem::try_from(Value::try_from_str(value)?) {
                            Ok(value) => value,
                            Err(_) => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "numbers".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        },
                    );
                }
                "hour_cycle" => {
                    preferences.hour_cycle =
                        Some(match HourCycle::try_from(&Value::try_from_str(value)?) {
                            Ok(value) => value,
                            Err(_) => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "hour_cycle".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        });
                }
                "calendar" => {
                    preferences.calendar_algorithm = Some(
                        match CalendarAlgorithm::try_from(&Value::try_from_str(value)?) {
                            Ok(value) => value,
                            Err(_) => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "calendar".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        },
                    );
                }
                _ => {
                    return Err(FormatterError::InvalidOption(
                        key.to_string(),
                        keyword_token.to_string(),
                        placeholder_token.to_string(),
                    ));
                }
            }
        }
        if field_set_builder.length.is_none() && defaults.length.is_some() {
            field_set_builder.length = defaults.length;
        }
        if date && field_set_builder.date_fields.is_none() && defaults.date_fields.is_some() {
            field_set_builder.date_fields = defaults.date_fields;
        }
        if time && field_set_builder.time_precision.is_none() && defaults.time_precision.is_some() {
            field_set_builder.time_precision = defaults.time_precision;
        }
        if field_set_builder.zone_style.is_none() && defaults.zone_style.is_some() {
            field_set_builder.zone_style = defaults.zone_style;
        }
        if field_set_builder.alignment.is_none() && defaults.alignment.is_some() {
            field_set_builder.alignment = defaults.alignment;
        }
        if zone && field_set_builder.year_style.is_none() && defaults.year_style.is_some() {
            field_set_builder.year_style = defaults.year_style;
        }

        // Trying CompositeFieldSet instead of passing FieldSetBuilder back
        let composite = match field_set_builder.build_composite() {
            Ok(value) => value,
            Err(error) => {
                return Err(FormatterError::InvalidOptionsCombination(
                    match error {
                        BuilderError::InvalidDateFields => "InvalidDateFields",
                        BuilderError::MissingDateFields => "MissingDateFields",
                        BuilderError::MissingTimePrecision => "MissingTimePrecision",
                        BuilderError::MissingZoneStyle => "MissingZoneStyle",
                        BuilderError::SuperfluousOptions(_) => "SuperfluousOptions",
                        _ => "Unknown",
                    }
                    .to_string(),
                    keyword_token.to_string(),
                    placeholder_token.to_string(),
                ));
            }
        };

        pattern.push(MessageFragment::PatternDateTime {
            placeholder: placeholder_token.to_string(),
            composite,
            preferences,
        });
    } else if keyword_token.as_str() == "duration" {
        #[cfg(feature = "experimental")]
        {
            let strings = pattern_selectors(tree, index, true, keyword_token, placeholder_token)?;

            let mut preferences: DurationFormatterPreferences = icu_language.as_ref().into();
            let mut options = DurationFormatterOptions::default();
            for (key, value) in strings.iter() {
                match key.as_str() {
                    "numbers" => {
                        preferences.numbering_system = Some(
                            match NumberingSystem::try_from(Value::try_from_str(value)?) {
                                Ok(value) => value,
                                Err(_) => {
                                    return Err(FormatterError::InvalidOptionValue(
                                        value.to_string(),
                                        "numbers".to_string(),
                                        placeholder_token.to_string(),
                                    ));
                                }
                            },
                        );
                    }
                    "year" => {
                        options.year_visibility =
                            field_display(value.as_str(), "year", placeholder_token)?
                    }
                    "month" => {
                        options.year_visibility =
                            field_display(value.as_str(), "month", placeholder_token)?
                    }
                    "week" => {
                        options.year_visibility =
                            field_display(value.as_str(), "week", placeholder_token)?
                    }
                    "day" => {
                        options.year_visibility =
                            field_display(value.as_str(), "day", placeholder_token)?
                    }
                    "hour" => {
                        options.year_visibility =
                            field_display(value.as_str(), "hour", placeholder_token)?
                    }
                    "minute" => {
                        options.year_visibility =
                            field_display(value.as_str(), "minute", placeholder_token)?
                    }
                    "second" => {
                        options.year_visibility =
                            field_display(value.as_str(), "second", placeholder_token)?
                    }
                    "millisecond" => {
                        options.year_visibility =
                            field_display(value.as_str(), "millisecond", placeholder_token)?
                    }
                    "microsecond" => {
                        options.year_visibility =
                            field_display(value.as_str(), "microsecond", placeholder_token)?
                    }
                    "nanosecond" => {
                        options.year_visibility =
                            field_display(value.as_str(), "nanosecond", placeholder_token)?
                    }
                    "fraction" => {
                        options.fractional_digits = match value.as_str() {
                            "all" => FractionalDigits::ShowAll,
                            "0" => FractionalDigits::Fixed(0), // Means none are displayed.
                            "1" => FractionalDigits::Fixed(1),
                            "2" => FractionalDigits::Fixed(2),
                            "3" => FractionalDigits::Fixed(3),
                            "4" => FractionalDigits::Fixed(4),
                            "5" => FractionalDigits::Fixed(5),
                            "6" => FractionalDigits::Fixed(6),
                            "7" => FractionalDigits::Fixed(7),
                            "8" => FractionalDigits::Fixed(8),
                            "9" => FractionalDigits::Fixed(9),
                            _ => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "fraction".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        }
                    }
                    "year_style" => {
                        options.year = match value.as_str() {
                            "none" => None,
                            "narrow" => Some(DurationYearStyle::Narrow),
                            "short" => Some(DurationYearStyle::Short),
                            "long" => Some(DurationYearStyle::Long),
                            _ => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "year_style".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        }
                    }
                    "month_style" => {
                        options.month = match value.as_str() {
                            "none" => None,
                            "narrow" => Some(MonthStyle::Narrow),
                            "short" => Some(MonthStyle::Short),
                            "long" => Some(MonthStyle::Long),
                            _ => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "month_style".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        }
                    }
                    "week_style" => {
                        options.week = match value.as_str() {
                            "none" => None,
                            "narrow" => Some(WeekStyle::Narrow),
                            "short" => Some(WeekStyle::Short),
                            "long" => Some(WeekStyle::Long),
                            _ => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "week_style".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        }
                    }
                    "day_style" => {
                        options.day = match value.as_str() {
                            "none" => None,
                            "narrow" => Some(DayStyle::Narrow),
                            "short" => Some(DayStyle::Short),
                            "long" => Some(DayStyle::Long),
                            _ => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "day_style".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        }
                    }
                    "hour_style" => {
                        options.hour = match value.as_str() {
                            "none" => None,
                            "narrow" => Some(HourStyle::Narrow),
                            "short" => Some(HourStyle::Short),
                            "long" => Some(HourStyle::Long),
                            "numeric" => Some(HourStyle::Numeric),
                            "two_digits" => Some(HourStyle::TwoDigit),
                            _ => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "hour_style".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        }
                    }
                    "minute_style" => {
                        options.minute = match value.as_str() {
                            "none" => None,
                            "narrow" => Some(MinuteStyle::Narrow),
                            "short" => Some(MinuteStyle::Short),
                            "long" => Some(MinuteStyle::Long),
                            "numeric" => Some(MinuteStyle::Numeric),
                            "two_digits" => Some(MinuteStyle::TwoDigit),
                            _ => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "minute_style".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        }
                    }
                    "second_style" => {
                        options.second = match value.as_str() {
                            "none" => None,
                            "narrow" => Some(SecondStyle::Narrow),
                            "short" => Some(SecondStyle::Short),
                            "long" => Some(SecondStyle::Long),
                            "numeric" => Some(SecondStyle::Numeric),
                            "two_digits" => Some(SecondStyle::TwoDigit),
                            _ => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "second_style".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        }
                    }
                    "millisecond_style" => {
                        options.millisecond = match value.as_str() {
                            "none" => None,
                            "narrow" => Some(MilliSecondStyle::Narrow),
                            "short" => Some(MilliSecondStyle::Short),
                            "long" => Some(MilliSecondStyle::Long),
                            "numeric" => Some(MilliSecondStyle::Numeric),
                            _ => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "millisecond_style".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        }
                    }
                    "microsecond_style" => {
                        options.microsecond = match value.as_str() {
                            "none" => None,
                            "narrow" => Some(MicroSecondStyle::Narrow),
                            "short" => Some(MicroSecondStyle::Short),
                            "long" => Some(MicroSecondStyle::Long),
                            "numeric" => Some(MicroSecondStyle::Numeric),
                            _ => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "microsecond_style".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        }
                    }
                    "nanosecond_style" => {
                        options.nanosecond = match value.as_str() {
                            "none" => None,
                            "narrow" => Some(NanoSecondStyle::Narrow),
                            "short" => Some(NanoSecondStyle::Short),
                            "long" => Some(NanoSecondStyle::Long),
                            "numeric" => Some(NanoSecondStyle::Numeric),
                            _ => {
                                return Err(FormatterError::InvalidOptionValue(
                                    value.to_string(),
                                    "nanosecond_style".to_string(),
                                    placeholder_token.to_string(),
                                ));
                            }
                        }
                    }
                    _ => {
                        return Err(FormatterError::InvalidOption(
                            key.to_string(),
                            keyword_token.to_string(),
                            placeholder_token.to_string(),
                        ));
                    }
                }
            }
            pattern.push(MessageFragment::PatternDuration {
                placeholder: placeholder_token.to_string(),
                preferences,
                options,
            });
        }
    } else if keyword_token.as_str() == "ordinal" {
        let strings = pattern_selectors(tree, index, false, keyword_token, placeholder_token)?;
        let mut other = false;
        for (selector, named) in strings.iter() {
            if PluralCategory::get_for_cldr_string(selector.as_str()).is_none() {
                return Err(FormatterError::InvalidSelector(
                    selector.to_string(),
                    keyword_token.to_string(),
                    placeholder_token.to_string(),
                ));
            }
            if !patterns.contains_key(named) {
                return Err(FormatterError::SelectorNamed(
                    named.to_string(),
                    selector.to_string(),
                    placeholder_token.to_string(),
                ));
            }
            if selector.as_str() == "other" {
                other = true;
            }
        }
        if !other {
            return Err(FormatterError::SelectorOther(
                keyword_token.to_string(),
                placeholder_token.to_string(),
            ));
        }
        let len = selectors.len();
        selectors.push(strings);
        pattern.push(MessageFragment::PatternComplex {
            placeholder: placeholder_token.to_string(),
            complex: ComplexType::Ordinal,
            selectors: len,
        });
    } else if keyword_token.as_str() == "plural" {
        let strings = pattern_selectors(tree, index, false, keyword_token, placeholder_token)?;
        let mut other = false;
        for (selector, named) in strings.iter() {
            if PluralCategory::get_for_cldr_string(selector.as_str()).is_none() {
                return Err(FormatterError::InvalidSelector(
                    selector.to_string(),
                    keyword_token.to_string(),
                    placeholder_token.to_string(),
                ));
            }
            if !patterns.contains_key(named) {
                return Err(FormatterError::SelectorNamed(
                    named.to_string(),
                    selector.to_string(),
                    placeholder_token.to_string(),
                ));
            }
            if selector.as_str() == "other" {
                other = true;
            }
        }
        if !other {
            return Err(FormatterError::SelectorOther(
                keyword_token.to_string(),
                placeholder_token.to_string(),
            ));
        }
        let len = selectors.len();
        selectors.push(strings);
        pattern.push(MessageFragment::PatternComplex {
            placeholder: placeholder_token.to_string(),
            complex: ComplexType::Plural,
            selectors: len,
        });
    } else if keyword_token.as_str() == "select" {
        let strings = pattern_selectors(tree, index, false, keyword_token, placeholder_token)?;
        for (selector, named) in strings.iter() {
            if !patterns.contains_key(named) {
                return Err(FormatterError::SelectorNamed(
                    named.to_string(),
                    selector.to_string(),
                    placeholder_token.to_string(),
                ));
            }
        }
        let len = selectors.len();
        selectors.push(strings);
        pattern.push(MessageFragment::PatternComplex {
            placeholder: placeholder_token.to_string(),
            complex: ComplexType::Select,
            selectors: len,
        });
    } else {
        return Err(FormatterError::InvalidKeyword(
            keyword_token.to_string(),
            placeholder_token.to_string(),
        ));
    }
    Ok(())
}

// Commands always returns static text
fn parse_command(
    pattern: &mut Vec<MessageFragment>,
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
    // peek ahead so not to interfere with while if not present.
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
        pattern.push(MessageFragment::Command {
            strings: parameters,
        });
    } else {
        let function = command_registry.command(&command_token.string)?;
        pattern.push(MessageFragment::Text(function(parameters)?));
    }
    Ok(())
}

fn pattern_selectors(
    tree: &Tree,
    index: &usize,
    option: bool,
    placeholder: &String,
    keyword: &String,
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
        let first_token = &tree.token(&tree.tokens(first).unwrap()[0]).string;
        let last = tree.first(selector).unwrap();
        if tree.node_type(last) != &NodeType::Identifier {
            return Err(FormatterError::NodeNotFound(NodeType::Identifier));
        }
        let last_token = &tree.token(&tree.tokens(last).unwrap()[0]).string;
        if pairs.contains_key(first_token) {
            if option {
                return Err(FormatterError::DuplicateOption(
                    first_token.to_string(),
                    keyword.to_string(),
                    placeholder.to_string(),
                ));
            }
            return Err(FormatterError::DuplicateSelector(
                first_token.to_string(),
                keyword.to_string(),
                placeholder.to_string(),
            ));
        }
        pairs.insert(first_token.to_string(), last_token.to_string());
    }
    Ok(pairs)
}

#[cfg(feature = "experimental")]
fn field_display(
    string: &str,
    option: &str,
    placeholder: &String,
) -> Result<Option<FieldDisplay>, FormatterError> {
    match string {
        "none" => Ok(None),
        "always" => Ok(Some(FieldDisplay::Always)),
        "auto" => Ok(Some(FieldDisplay::Auto)),
        _ => Err(FormatterError::InvalidOptionValue(
            string.to_string(),
            option.to_string(),
            placeholder.to_string(),
        )),
    }
}

fn parse_length(
    string: &String,
    option: &str,
    placeholder: &String,
) -> Result<Length, FormatterError> {
    match string.as_str() {
        "long" => Ok(Length::Long),
        "medium" => Ok(Length::Medium),
        "short" => Ok(Length::Short),
        _ => Err(FormatterError::InvalidOptionValue(
            string.to_string(),
            option.to_string(),
            placeholder.to_string(),
        )),
    }
}

#[derive(Clone)]
enum ComplexType {
    Plural,
    Ordinal,
    Select,
}

#[derive(Clone)]
enum MessageFragment {
    Text(String),
    NumberSign(usize),
    PatternString(String),
    PatternDecimal {
        placeholder: String,
        preferences: DecimalFormatterPreferences,
        options: DecimalFormatterOptions,
    },
    PatternDateTime {
        placeholder: String,
        composite: CompositeFieldSet,
        preferences: DateTimeFormatterPreferences,
    },
    #[cfg(feature = "experimental")]
    PatternDuration {
        placeholder: String,
        preferences: DurationFormatterPreferences,
        options: DurationFormatterOptions,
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

pub enum FieldSet {
    D(fieldsets::D),
    DT(fieldsets::DT),
}
