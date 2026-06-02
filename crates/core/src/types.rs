// This file is part of `i18n_core-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_core-rizzen-yazston` crate.

use crate::TaggedString;
use fixed_decimal::{Signed, UnsignedDecimal};
use icu_calendar::{AnyCalendar, Date};
use icu_time::{DateTime, Time, TimeZoneInfo, ZonedDateTime, zone::models::AtTime};
use std::collections::HashMap;

#[cfg(feature = "experimental")]
use icu_experimental::duration::Duration;

#[cfg(not(feature = "sync"))]
use std::rc::Rc as RefCount;

#[cfg(feature = "sync")]
#[cfg(target_has_atomic = "ptr")]
use std::sync::Arc as RefCount;

/// A simple data structure containing the data for localisation of an enum or
/// struct.
#[derive(Debug, Clone)]
pub struct LocalisationData {
    /// Is the collection identifier to use when retrieving a localisation string
    /// from a repository,
    pub collection: String,

    /// Is the pattern string identifier to use when retrieving a localisation
    /// string from a repository,
    pub identifier: String,

    /// The values to use during localisation. A value of `None` indicates no
    /// localisation as the message is a literal string.
    pub values: Option<HashMap<String, PlaceholderValue>>,
}

/// An enum consists of a selection of Rust primitives, ICU4X types,
/// [`LocalisationData`] and [`TaggedString`] for messages.
#[derive(Debug, Clone)]
pub enum PlaceholderValue {
    /// Contains a [`String`].
    String(String),

    /// Contains a signed integer value up to 128 bits ([`i128`]).
    Integer(i128),

    /// Contains a unsigned integer value up to 128 bits ([`u128`]).
    Unsigned(u128),

    /// Contains a float value up to 64 bits ([`f64`]).
    Float(f64),

    /// Contains a [`TaggedString`].
    TaggedString(TaggedString),

    /// Similar to [`TaggedString`], just a tuple of localised string (first) and
    /// the language tag (last).
    Localised(RefCount<String>, RefCount<String>),

    /// Contains a [`LocalisationData`].
    LocalisationData(LocalisationData),

    /// Contains a ICU4X [`Signed`]`<`[`UnsignedDecimal`]`>`.
    Decimal(Signed<UnsignedDecimal>),

    /// Contains a ICU4X ([`ZonedDateTime`]`<`[`AnyCalendar`]`,
    /// [`TimeZoneInfo`]`<`[`AtTime`]`>>`.
    ZonedDateTime(ZonedDateTime<AnyCalendar, TimeZoneInfo<AtTime>>),

    /// Contains a ICU4X [`DateTime`]`<`[`AnyCalendar`]`>`.
    DateTime(DateTime<AnyCalendar>),

    /// Contains a ICU4X [`Date`]`<`[`AnyCalendar`]`>`.
    Date(Date<AnyCalendar>),

    /// Contains a ICU4X [`Time`].
    Time(Time),

    /// An alternative to `ZonedDateTime`, `DateTime`, `Date` and `Time` variants.
    ZonedDateTimeOptional(
        Option<Date<AnyCalendar>>,
        Option<Time>,
        Option<TimeZoneInfo<AtTime>>,
    ),

    #[cfg(feature = "experimental")]
    /// Contains a ICU4X [`Duration`].
    ///
    /// __Enabled with the `experimental` Cargo feature.__
    Duration(Duration),
}
