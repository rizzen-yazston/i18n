// This file is part of `i18n_utility-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_utility-rizzen-yazston` crate.

#![allow(unexpected_cfgs)]

use crate::{LocalisationData, LocalisationErrorTrait, LocalisationTrait, PlaceholderValue};
use core::fmt::{Display, Formatter, Result};
use icu_locid::ParserError;
use std::{
    collections::HashMap,
    error::Error, // Experimental in `core` crate.
};

/// The `RegistryError` type consists of the follow:
///
/// * `LanguageIdentifier`: Wraps the ICU's [`ParserError`],
///
/// else if cargo feature `extend` is enabled:
///
/// * `Locale`: Wraps the ICU's `ParserError`.
#[derive(Debug, PartialEq, Copy, Clone)]
#[non_exhaustive]
pub enum RegistryError {
    #[cfg(not(feature = "extend"))]
    LanguageIdentifier(ParserError),
    #[cfg(feature = "extend")]
    Locale(ParserError),
}

impl LocalisationErrorTrait for RegistryError {}

impl LocalisationTrait for RegistryError {
    fn localisation_data(&self) -> LocalisationData {
        let type_string = PlaceholderValue::String("RegistryError".to_string());
        match self {
            #[cfg(not(feature = "extend"))]
            RegistryError::LanguageIdentifier(error) => {
                // Currently no localisation is available for this error type: ParserError.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("LanguageIdentifier".to_string()),
                );
                values.insert(
                    "error".to_string(),
                    PlaceholderValue::String(error.to_string()),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum_embedded".to_string(),
                    values: Some(values),
                }
            }

            #[cfg(feature = "extend")]
            RegistryError::Locale(error) => {
                // Currently no localisation is available for this error type: ParserError.
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Locale".to_string()),
                );
                values.insert(
                    "error".to_string(),
                    PlaceholderValue::String(error.to_string()),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum_embedded".to_string(),
                    values: Some(values),
                }
            }
        }
    }
}

impl Display for RegistryError {
    fn fmt(&self, formatter: &mut Formatter) -> Result {
        match self {
            #[cfg(not(feature = "extend"))]
            RegistryError::LanguageIdentifier(ref error) => {
                write!(formatter, "RegistryError::LanguageIdentifier: [{}].", error)
            }

            #[cfg(feature = "extend")]
            RegistryError::Locale(ref error) => {
                write!(formatter, "RegistryError::Locale: [{}].", error)
            }
        }
    }
}

// Source is embedded in the enum value.
impl Error for RegistryError {}

impl From<ParserError> for RegistryError {
    #[cfg(not(feature = "extend"))]
    fn from(error: ParserError) -> RegistryError {
        RegistryError::LanguageIdentifier(error)
    }

    #[cfg(feature = "extend")]
    fn from(error: ParserError) -> RegistryError {
        RegistryError::Locale(error)
    }
}

/// Parsing error during decomposing of an ISO date-time string.
///
/// The `DateTimeError` type consists of the follow:
///
/// * Empty: Empty string or string with only contains `T`,
///
/// * DateTime: More than one `T` was found,
///
/// * StartCharacter: Invalid start character for the date,
///
/// * BasicDate: Invalid string length for the basic date format,
///
/// * ExtendedDate: The date has more than two hyphen separators,
///
/// * Year: Invalid string for the year,
///
/// * Month: Invalid string for the month,
///
/// * Day: Invalid string for the day,
///
/// * TimeZone: Invalid string for time zone,
///
/// * BasicTime: Invalid string length for the basic time format,
///
/// * ExtendedTime: The date has more than two colon separators,
///
/// * Hour: Invalid string for the hour,
///
/// * Minute: Invalid string for the minute,
///
/// * Second: Invalid string for the second,
///
/// * Decimal: Invalid string for the decimal fraction,
///
/// * TimeZoneHour: Invalid string for the time zone hour,
///
/// * TimeZoneMinute: Invalid string for the time zone minute,
///
/// * TimeZoneExtended: The time zone format does not match the time format,
///
/// * BasicExtended: The format differs between the date and time components.
#[derive(Debug, PartialEq, Copy, Clone)]
#[non_exhaustive]
pub enum IsoDateTimeError {
    Empty,
    DateTime,
    StartCharacter,
    BasicDate,
    ExtendedDate,
    Year,
    Month,
    Day,
    TimeZone,
    BasicTime,
    ExtendedTime,
    Hour,
    Minute,
    Second,
    Decimal,
    TimeZoneHour,
    TimeZoneMinute,
    TimeZoneExtended,
    BasicExtended,
}

impl LocalisationErrorTrait for IsoDateTimeError {}

impl LocalisationTrait for IsoDateTimeError {
    fn localisation_data(&self) -> LocalisationData {
        let type_string = PlaceholderValue::String("IsoDateTimeError".to_string());
        match self {
            IsoDateTimeError::Empty => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "empty".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Empty".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::DateTime => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "date_time".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("DateTime".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::StartCharacter => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "start_character".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("StartCharacter".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::BasicDate => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "basic_date".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("BasicDate".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::ExtendedDate => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "extended_date".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("ExtendedDate".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::Year => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "year".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Year".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::Month => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "month".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Month".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::Day => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "day".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Day".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::TimeZone => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "time_zone".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("TimeZone".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::BasicTime => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "basic_time".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("BasicTime".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::ExtendedTime => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "extended_time".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("ExtendedTime".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::Hour => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "hour".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Hour".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::Minute => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "minute".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Minute".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::Second => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "second".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Second".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::Decimal => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "decimal".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("Decimal".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::TimeZoneHour => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "time_zone_hour".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("TimeZoneHour".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::TimeZoneMinute => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "time_zone_minute".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("TimeZoneMinute".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::TimeZoneExtended => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "time_zone_extended".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("TimeZoneExtended".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
            IsoDateTimeError::BasicExtended => {
                let message = LocalisationData {
                    collection: "i18n_utility".to_string(),
                    identifier: "basic_extended".to_string(),
                    values: None,
                };
                let mut values = HashMap::<String, PlaceholderValue>::new();
                values.insert("type".to_string(), type_string);
                values.insert(
                    "variant".to_string(),
                    PlaceholderValue::String("BasicExtended".to_string()),
                );
                values.insert(
                    "message".to_string(),
                    PlaceholderValue::LocalisationData(message),
                );
                LocalisationData {
                    collection: "i18n_localiser".to_string(),
                    identifier: "error_format_enum".to_string(),
                    values: Some(values),
                }
            }
        }
    }
}

impl Display for IsoDateTimeError {
    fn fmt(&self, formatter: &mut Formatter) -> Result {
        match self {
            IsoDateTimeError::Empty => write!(
                formatter,
                "IsoDateTimeError::Empty: Provided string is either empty string or only contains ‘T’."
            ),
            IsoDateTimeError::DateTime => write!(
                formatter,
                "IsoDateTimeError::DateTime: More than one time separator ‘T’ was found."
            ),
            IsoDateTimeError::StartCharacter => write!(
                formatter,
                "IsoDateTimeError::StartCharacter: The date component start with an invalid character."
            ),
            IsoDateTimeError::BasicDate => write!(
                formatter,
                "IsoDateTimeError::BasicDate: Invalid string length for the basic date format."
            ),
            IsoDateTimeError::ExtendedDate => write!(
                formatter,
                "IsoDateTimeError::ExtendedDate: The date component has more than two hyphen ‘-’ separators."
            ),
            IsoDateTimeError::Year => write!(
                formatter,
                "IsoDateTimeError::Year: Invalid string for the year part."
            ),
            IsoDateTimeError::Month => write!(
                formatter,
                "IsoDateTimeError::Year: Invalid string for the month part."
            ),
            IsoDateTimeError::Day => write!(
                formatter,
                "IsoDateTimeError::Year: Invalid string for the day part."
            ),
            IsoDateTimeError::TimeZone => write!(
                formatter,
                "IsoDateTimeError::TimeZone: Invalid string for the time zone component."
            ),
            IsoDateTimeError::BasicTime => write!(
                formatter,
                "IsoDateTimeError::BasicTime: Invalid string length for the basic time format."
            ),
            IsoDateTimeError::ExtendedTime => write!(
                formatter,
                "IsoDateTimeError::ExtendedTime: The time component has more than two colon \
                 ‘:’ separators."
            ),
            IsoDateTimeError::Hour => write!(
                formatter,
                "IsoDateTimeError::Hour: Invalid string for the hour part."
            ),
            IsoDateTimeError::Minute => write!(
                formatter,
                "IsoDateTimeError::Minute: Invalid string for the minute part."
            ),
            IsoDateTimeError::Second => write!(
                formatter,
                "IsoDateTimeError::Second: Invalid string for the second part."
            ),
            IsoDateTimeError::Decimal => write!(
                formatter,
                "IsoDateTimeError::Decimal: Invalid string for the decimal fraction part."
            ),
            IsoDateTimeError::TimeZoneHour => write!(
                formatter,
                "IsoDateTimeError::TimeZoneHour: Invalid string for the time zone hour part."
            ),
            IsoDateTimeError::TimeZoneMinute => write!(
                formatter,
                "IsoDateTimeError::TimeZoneMinute: Invalid string for the time zone minute part."
            ),
            IsoDateTimeError::TimeZoneExtended => write!(
                formatter,
                "IsoDateTimeError::TimeZoneExtended: The time component is basic format while \
                the time zone component is extended format, or visa versa."
            ),
            IsoDateTimeError::BasicExtended => write!(
                formatter,
                "IsoDateTimeError::BasicExtended: The date component is basic format while \
                the time component is extended format, or visa versa."
            ),
        }
    }
}

// Source is embedded in the enum value.
impl Error for IsoDateTimeError {}
