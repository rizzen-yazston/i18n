// This file is part of `i18n_utility-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_utility-rizzen-yazston` crate.

use crate::{LanguageTag, TaggedString};
use fixed_decimal::{Signed, UnsignedDecimal}; //FixedDecimal;
use icu_calendar::{AnyCalendar, Date}; //, Iso};
use icu_time::{DateTime, Time, TimeZoneInfo, ZonedDateTime, zone::models::AtTime};
use std::collections::HashMap;

#[cfg(not(feature = "experimental"))]
use icu_experimental::duration::Duration;

#[cfg(not(feature = "sync"))]
use std::rc::Rc as RefCount;

#[cfg(feature = "sync")]
#[cfg(target_has_atomic = "ptr")]
use std::sync::Arc as RefCount;

/// A simple data structure containing the data for localisation of an enum or
/// struct.
///
/// `collection`: Is the collection identifier to use when retrieving a
///   localisation string from a repository,
///
/// `identifier`: Is the pattern string identifier to use when retrieving a
///   localisation string from a repository,
///
/// `values`: The values to use during localisation. A value of `None` indicates
///   no localisation as the message is a literal string.
#[derive(Debug, Clone)]
pub struct LocalisationData {
    pub collection: String,
    pub identifier: String,
    pub values: Option<HashMap<String, PlaceholderValue>>,
}

/// An enum consists of a selection of Rust primitives, ICU4X types,
/// [`LocalisationData`] and [`TaggedString`] for messages.
///
/// Note: `Duration` is only available when the crate feature `experimental` is
/// enabled.
#[derive(Debug, Clone)]
pub enum PlaceholderValue {
    String(String),
    Integer(i128),
    Unsigned(u128),
    Float(f64),
    TaggedString(TaggedString),
    Localised(RefCount<String>, RefCount<LanguageTag>),
    LocalisationData(LocalisationData),
    Decimal(Signed<UnsignedDecimal>),
    ZonedDateTime(ZonedDateTime<AnyCalendar, TimeZoneInfo<AtTime>>),
    DateTime(DateTime<AnyCalendar>),
    Date(Date<AnyCalendar>),
    Time(Time),
    ZonedDateTimeOptional(
        Option<Date<AnyCalendar>>,
        Option<Time>,
        Option<TimeZoneInfo<AtTime>>,
    ),

    #[cfg(not(feature = "experimental"))]
    Duration(Duration),
}
