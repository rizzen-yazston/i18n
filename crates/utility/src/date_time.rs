// This file is part of `i18n_utility-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_utility-rizzen-yazston` crate.

use crate::IsoDateTimeError;

#[cfg(feature = "log")]
use log::{debug, trace};

/// Parses an ISO time string into individual components as a tuple `(bool,
/// usize, Option<int32>, Option<u8>, Option<u8>, usize, Option<u8>, Option<u8>,
/// Option<u8>, Option<u32>, Option<(i8, Option<u8>, bool))` representing
/// whether extended format was used, number of date parts parsed, year, month,
/// day, number of time parts parsed, hour, minute, second, microsecond, and
/// optional time zone (hour, minute, zulu). The caller can decided whether to
/// treat `None` values as errors, or substitute the `None` with default values.
///
/// See `parse_iso_date()` for information regarding the date component, and see
/// `parse_iso_time()` for information regarding the time component.
///
/// If string is empty or both components are missing (that is string contains
/// just a `T`) then `IsoDateTimeError::Empty` is returned.
pub fn parse_iso_date_time(
    string: &str,
) -> Result<
    (
        bool, // extended format used
        usize,
        Option<i32>,
        Option<u8>,
        Option<u8>, // date
        usize,
        Option<u8>,
        Option<u8>,
        Option<u8>,
        Option<u32>,                    // time
        Option<(i8, Option<u8>, bool)>, //time zone
    ),
    IsoDateTimeError,
> {
    if string.is_empty() {
        return Err(IsoDateTimeError::Empty);
    }
    let mut year: Option<i32> = None;
    let mut month: Option<u8> = None;
    let mut day: Option<u8> = None;
    let mut hour: Option<u8> = None;
    let mut minute: Option<u8> = None;
    let mut second: Option<u8> = None;
    let mut nanosecond: Option<u32> = None;
    let mut time_zone: Option<(i8, Option<u8>, bool)> = None;
    let mut extended_date: bool = false;
    let mut extended_time: bool = false;
    let mut date_parts = 0;
    let mut time_parts = 0;
    #[allow(unused_assignments)]
    let mut year_temp: i32 = 0;
    #[allow(unused_assignments)]
    let mut hour_temp: u8 = 0;
    let parts: Vec<&str> = string.split('T').collect();
    if parts.len() > 2 {
        return Err(IsoDateTimeError::DateTime);
    }
    if parts.len() == 2 {
        if !parts[0].is_empty() {
            (extended_date, date_parts, year_temp, month, day) = parse_iso_date(parts[0])?;
            year = Some(year_temp);
        }
        if !parts[1].is_empty() {
            (
                extended_time,
                time_parts,
                hour_temp,
                minute,
                second,
                nanosecond,
                time_zone,
            ) = parse_iso_time(parts[1])?;
            hour = Some(hour_temp);
        }
        if date_parts == 0 && time_parts == 0 {
            return Err(IsoDateTimeError::Empty);
        }
        if extended_date {
            if time_parts != 1 && !extended_time {
                return Err(IsoDateTimeError::BasicExtended);
            }
        } else {
            if date_parts != 1 && extended_time {
                return Err(IsoDateTimeError::BasicExtended);
            }
        }
    } else {
        (extended_date, date_parts, year_temp, month, day) = parse_iso_date(parts[0])?;
        year = Some(year_temp);
    }
    Ok((
        extended_date,
        date_parts,
        year,
        month,
        day,
        time_parts,
        hour,
        minute,
        second,
        nanosecond,
        time_zone,
    ))
}

/// Parses an ISO 8601 date string into individual components as a tuple
/// `(int32, Option<u8>, Option<u8>, usize, bool)` representing whether extended
/// format was used, number of date parts parsed, year, month, and day. The
/// `None` values indicates substring was not present for the respective part.
///
/// Supported ISO 8601 extended and basic formats:
///   YYYY-MM-DD or YYYYMMDD
///   YYYY-MM
///   YYYY
///
/// Supported ISO 8601 expanded formats:
///   ±YYYYY-MM-DD
///   ±YYYYY-MM
///   ±YYYYY
///
/// where:
///   ± refers to either + or -.
///   YYYY refers to zero-padded year with - prefix, range of 0000 to 9999
///     (1 BC to 9999 AD).
///   YYYYY refers to 5 or more digits with either + or - prefix. For dates from
///     -1 (2 BC) to -9999 (10_000 BC), zero-pad the year, i.e. -00001, -00345,
///     -07352. The minimum supported year is `-2_147_483_648` and maximum
///     supported year is `2_147_483_647`, due to `i32` type being used for the
///     year.
///   MM refers to a zero-padded month, range of 01 to 12.
///   DD refers to a zero-padded day, range of 01 to 31.
///
/// Note: Currently ISO 8601 does not allow the YYYYMM format due to historical
/// data using the obsolete YYMMDD format.
///
/// Note: The parser only separates the date components into individual values,
/// thus no range checks are done on the individual values. Range checks are to
/// be done by other rust crates at the time of creating date instances.
///
/// Note: ICU4X `Date` type supports the year to be in the range of
/// `-2_147_483_648` to `2_147_483_647`. Other crates may have smaller supported
/// range.
///
/// Currently ISO 8601 _Week_ and _Ordinal date_ formats are not supported as
/// there are no methods available for ICU4X `Date<Iso>` type for creating
/// structs using the week number or the ordinal day of the year.
pub fn parse_iso_date(
    string: &str,
) -> Result<(bool, usize, i32, Option<u8>, Option<u8>), IsoDateTimeError> {
    #[cfg(feature = "log")]
    trace!("Decompose ISO date string into year, month, day components.");

    #[allow(unused_assignments)]
    let mut year: i32 = 0;
    let mut month: Option<u8> = None;
    let mut day: Option<u8> = None;
    let mut extended: bool = false;
    let mut expanded: bool = false;
    #[allow(unused_assignments)]
    let mut date_parts = 1usize;
    let mut iterator = string.chars();
    let Some(character) = iterator.next() else {
        return Err(IsoDateTimeError::Empty);
    };
    let parts: Vec<&str> = if character == '+' {
        expanded = true;
        extended = true;
        string.strip_prefix('+').unwrap().split('-').collect()
    } else if character == '-' {
        expanded = true;
        extended = true;
        string.strip_prefix('-').unwrap().split('-').collect()
    } else {
        string.split('-').collect()
    };
    if parts.len() > 3 {
        return Err(IsoDateTimeError::ExtendedDate);
    }

    // Year
    if parts[0].len() < 4 {
        return Err(IsoDateTimeError::Year);
    } else if parts[0].len() == 4 {
        // YYYY
        year = match parts[0].parse::<i32>() {
            Ok(value) => value,
            Err(_) => return Err(IsoDateTimeError::Year),
        };
    } else {
        if expanded {
            // ±YYYYY
            if parts[0].len() < 5 || parts[0].len() > 10 {
                return Err(IsoDateTimeError::Year);
            }
            year = match parts[0].parse::<i32>() {
                Ok(value) => value,
                Err(_) => return Err(IsoDateTimeError::Year),
            };
            if character == '-' {
                if year == 0 {
                    return Err(IsoDateTimeError::Year);
                }
                year = 0 - year;
            }
        } else {
            // ISO 8601 may re-add YYYYMM in the future, once most historical data has been
            // converted from YYMMDD.

            // YYYYMMDD
            if parts[0].len() != 8 {
                return Err(IsoDateTimeError::BasicDate);
            }
            year = match parts[0][0..=3].parse::<i32>() {
                Ok(value) => value,
                Err(_) => return Err(IsoDateTimeError::Year),
            };
            month = match parts[0][4..=5].parse::<u8>() {
                Ok(value) => Some(value),
                Err(_) => return Err(IsoDateTimeError::Month),
            };
            day = match parts[0][6..=7].parse::<u8>() {
                Ok(value) => Some(value),
                Err(_) => return Err(IsoDateTimeError::Day),
            };
            date_parts = 3;
        }
    }

    // Extended formats
    // Month: YYYY-MM, ±YYYYY-MM
    if parts.len() > 1 {
        extended = true;
        if parts[1].len() != 2 {
            return Err(IsoDateTimeError::Month);
        }
        month = match parts[1].parse::<u8>() {
            Ok(value) => Some(value),
            Err(_) => return Err(IsoDateTimeError::Month),
        };
        date_parts = 2;
    }

    // Day: YYYY-MM-DD, ±YYYYY-MM-DD
    if parts.len() == 3 {
        if parts[2].len() != 2 {
            return Err(IsoDateTimeError::Day);
        }
        day = match parts[2].parse::<u8>() {
            Ok(value) => Some(value),
            Err(_) => return Err(IsoDateTimeError::Day),
        };
        date_parts = 3;
    }

    Ok((extended, date_parts, year, month, day))
}

/// Parses an ISO time string into individual components as a tuple `(u8,
/// Option<u8>, Option<u8>, Option<u32>, Option<(i8, Option<u8>, bool), bool)`
/// representing whether extended format was used, number of time parts parsed,
/// hour, minute, second, nanasecond, and optional time zone (hour, minute,
/// zulu). The `None` values indicates substring was not present for the
/// respective part, or after decimal fraction evaluation was done.
///
/// Supported ISO 8601 extended and basic formats:
///   Thh:mm:ss.nnn or Thhmmss.nnn
///   Thh:mm:ss or Thhmmss
///   Thh:mm.nnn or Thhmm.nnn
///   Thh:mm or Thhmm
///   Thh.nnn
///   Thh
/// where:
///   T refers to the time separator from date. Even though required by ISO
///     8601, it is optional here.
///   hh refers to a zero-padded hour, range of 00 to 24 (24 used to represent
///     last instance of the day 24:00:00).
///   mm refers to a zero-padded minute, range of 00 to 59.
///   ss refers to a zero-padded second, range of 00 to 60 (where 60 is only
///     used to denote an added leap second).
///   nnn refers to a decimal fraction, range of 000_000_000 to 999_999_999.
///     Example:
///         after second: .75 would be 750_000_000 nanoseconds.
///         after minute: .251674361 would be 15 seconds and 100_461_660
///             nanoseconds.
///         after hour: .581436 would be 34 minutes, 53 seconds and 169_600_000
///             nanoseconds.
///
/// Note: The parser only separates the time components into individual values,
/// thus no range checks are done on the indiviual values. Range checks are to
/// be done by other rust crates at the time of creating time instances.
///
/// Time zones are not supported by ICU4X `Time`, though they are included for
/// completeness.
/// - time zones ( Z (for UCT 00:00), ±hh:mm, ±hhmm, ±hh ).
///
/// Note: -00:00 or -0000 are not supported by ISO 8601.
///
/// Note: When no time zone is specified the time is treated as local time, and
/// the time zone value is represented as `None`.
pub fn parse_iso_time(
    string: &str,
) -> Result<
    (
        bool,
        usize,
        u8,
        Option<u8>,
        Option<u8>,
        Option<u32>,
        Option<(i8, Option<u8>, bool)>,
    ),
    IsoDateTimeError,
> {
    #[cfg(feature = "log")]
    trace!(
        "Decompose ISO time string into Hour, minute, seconds, microsecond, optional time zone."
    );

    #[allow(unused_assignments)]
    let mut hour: u8 = 0;
    let mut minute: Option<u8> = None;
    let mut second: Option<u8> = None;
    let mut nanosecond: Option<u32> = None;
    let mut time_zone: Option<(i8, Option<u8>, bool)> = None;
    let mut extended: bool = false;
    let mut time_zone_part: Option<&str> = None;
    let mut time_zone_negative: bool = false;
    let mut decimal_part: Option<&str> = None;
    #[allow(unused_assignments)]
    let mut time_parts = 0usize;
    let mut time_start = match string.strip_prefix('T') {
        None => string,
        Some(value) => value,
    };
    if time_start.is_empty() {
        return Err(IsoDateTimeError::Empty);
    }

    // Split off time zone.
    let parts: Vec<&str> = time_start.split('Z').collect();
    if parts.len() > 2 {
        return Err(IsoDateTimeError::TimeZone);
    } else if parts.len() == 2 {
        if parts[1].len() > 0 {
            return Err(IsoDateTimeError::TimeZone);
        }
        time_start = parts[0];
        time_zone = Some((0, None, true));
    } else {
        let parts: Vec<&str> = time_start.split('+').collect();
        if parts.len() > 2 {
            return Err(IsoDateTimeError::TimeZone);
        } else if parts.len() == 2 {
            time_start = parts[0];
            time_zone_part = Some(parts[1]);
        } else {
            let parts: Vec<&str> = time_start.split('-').collect();
            if parts.len() > 2 {
                return Err(IsoDateTimeError::TimeZone);
            } else if parts.len() == 2 {
                time_start = parts[0];
                time_zone_part = Some(parts[1]);
                time_zone_negative = true;
            }
        }
    }

    // Time part: split off decimal.
    let parts: Vec<&str> = time_start.split('.').collect();
    if parts.len() > 2 {
        return Err(IsoDateTimeError::Decimal);
    } else if parts.len() == 2 {
        time_start = parts[0];
        decimal_part = Some(parts[1]);
    } else {
        let parts: Vec<&str> = time_start.split(',').collect();
        if parts.len() > 2 {
            return Err(IsoDateTimeError::Decimal);
        } else if parts.len() == 2 {
            time_start = parts[0];
            decimal_part = Some(parts[1]);
        }
    }
    let parts: Vec<&str> = time_start.split(':').collect();
    if parts.len() > 3 {
        return Err(IsoDateTimeError::ExtendedTime);
    }

    // Hour
    if parts[0].len() < 2 {
        return Err(IsoDateTimeError::Hour);
    } else if parts[0].len() == 2 {
        // Thh
        hour = match parts[0].parse::<u8>() {
            Ok(value) => value,
            Err(_) => return Err(IsoDateTimeError::Hour),
        };
        time_parts = 1;
    } else {
        if parts[0].len() != 4 && parts[0].len() != 6 {
            return Err(IsoDateTimeError::BasicTime);
        }

        // Thhmm
        hour = match parts[0][0..=1].parse::<u8>() {
            Ok(value) => value,
            Err(_) => return Err(IsoDateTimeError::Hour),
        };
        minute = match parts[0][2..=3].parse::<u8>() {
            Ok(value) => Some(value),
            Err(_) => return Err(IsoDateTimeError::Minute),
        };
        time_parts = 2;
        if parts[0].len() == 6 {
            // Thhmmss
            second = match parts[0][4..=5].parse::<u8>() {
                Ok(value) => Some(value),
                Err(_) => return Err(IsoDateTimeError::Second),
            };
            time_parts = 3;
        }
    }

    // Extended formats
    // Minute: Thh:mm
    if parts.len() > 1 {
        extended = true;
        if parts[1].len() != 2 {
            return Err(IsoDateTimeError::Minute);
        }
        minute = match parts[1].parse::<u8>() {
            Ok(value) => Some(value),
            Err(_) => return Err(IsoDateTimeError::Minute),
        };
        time_parts = 2;
    }

    // Second: Thh:mm:ss
    if parts.len() == 3 {
        if parts[2].len() != 2 {
            return Err(IsoDateTimeError::Second);
        }
        second = match parts[2].parse::<u8>() {
            Ok(value) => Some(value),
            Err(_) => return Err(IsoDateTimeError::Second),
        };
        time_parts = 3;
    }

    // Handle the decimal part.
    if decimal_part.is_some() {
        if second.is_some() {
            nanosecond = match string_to_u32(decimal_part.unwrap()) {
                Some(value) => Some(value),
                None => return Err(IsoDateTimeError::Decimal),
            };
        } else if minute.is_some() {
            let numerator = match string_to_u32(decimal_part.unwrap()) {
                Some(value) => value,
                None => return Err(IsoDateTimeError::Decimal),
            };
            let big = numerator as u64 * 60;
            second = Some((big / 1_000_000_000) as u8);
            let big_nano = (big % 1_000_000_000) as u32;
            if big_nano != 0 {
                nanosecond = Some(big_nano);
            }
        } else {
            let numerator = match string_to_u32(decimal_part.unwrap()) {
                Some(value) => value,
                None => return Err(IsoDateTimeError::Decimal),
            };
            let big_minute = numerator as u64 * 60;
            minute = Some((big_minute / 1_000_000_000) as u8);
            let big_second = (big_minute % 1_000_000_000) * 60;
            if big_second != 0 {
                second = Some((big_second / 1_000_000_000) as u8);
                let big_nano = (big_second % 1_000_000_000) as u32;
                if big_nano != 0 {
                    nanosecond = Some(big_nano);
                }
            }
        }
    }

    // Time zone
    if time_zone_part.is_some() {
        #[allow(unused_assignments)]
        let mut hour: i8 = 0;
        let mut minute: Option<u8> = None;
        let parts: Vec<&str> = time_zone_part.unwrap().split(':').collect();
        if parts.len() > 2 {
            return Err(IsoDateTimeError::TimeZone);
        }

        // Hour
        if parts[0].len() < 2 {
            return Err(IsoDateTimeError::TimeZoneHour);
        } else if parts[0].len() == 2 {
            // ±hh
            hour = match parts[0].parse::<i8>() {
                Ok(value) => value,
                Err(_) => return Err(IsoDateTimeError::TimeZoneHour),
            };
        } else {
            if parts[0].len() != 4 {
                return Err(IsoDateTimeError::TimeZone);
            }
            if extended {
                return Err(IsoDateTimeError::TimeZoneExtended);
            }
            // ±hhmm
            hour = match parts[0][0..=1].parse::<i8>() {
                Ok(value) => value,
                Err(_) => return Err(IsoDateTimeError::TimeZoneHour),
            };
            minute = match parts[0][2..=3].parse::<u8>() {
                Ok(value) => Some(value),
                Err(_) => return Err(IsoDateTimeError::TimeZoneMinute),
            };
        }

        // Minute: ±hh::mm
        if parts.len() == 2 {
            if !extended {
                return Err(IsoDateTimeError::TimeZoneExtended);
            }
            if parts[1].len() != 2 {
                return Err(IsoDateTimeError::TimeZoneMinute);
            }
            minute = match parts[1].parse::<u8>() {
                Ok(value) => Some(value),
                Err(_) => return Err(IsoDateTimeError::TimeZoneMinute),
            };
        }

        if time_zone_negative && hour != 0 {
            hour = 0 - hour;
        }
        if time_zone_negative && hour == 0 && (minute.is_none() || *minute.as_ref().unwrap() == 0) {
            return Err(IsoDateTimeError::TimeZone);
        }
        time_zone = Some((hour, minute, false));
    }

    Ok((
        extended, time_parts, hour, minute, second, nanosecond, time_zone,
    ))
}

/// Convert a string of 1 to 9 digits in length to a `u32` representing the
/// numerator of the fraction's denominator of 1_000_000_000.
///
/// Return of `None` indicates failure.
fn string_to_u32(string: &str) -> Option<u32> {
    if string.is_empty() || string.len() > 9 {
        return None;
    }
    let mut iterator = string.chars();
    let character = iterator.next().unwrap();
    if !character.is_ascii_digit() {
        return None;
    }
    let mut value: u32 = character.to_digit(10)?;
    while let Some(character) = iterator.next() {
        value = value * 10 + character.to_digit(10)?;
    }
    let mut x = 9;
    while x - string.len() != 0 {
        value *= 10;
        x -= 1;
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    // Date tests

    #[test]
    fn parse_date_empty() {
        match parse_iso_date("") {
            Err(error) => match error {
                IsoDateTimeError::Empty => {}
                _ => panic!("Must have Err(IsoDateTimeError::Empty)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::Empty).");
            }
        }
    }

    // Currently YYYYMM is not supported to obsolete YYMMDD existing in old data.
    #[test]
    fn parse_date_basic_without_day() {
        match parse_iso_date("453711") {
            Err(error) => match error {
                IsoDateTimeError::BasicDate => {}
                _ => panic!("Must have Err(IsoDateTimeError::BasicDate)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::BasicDate).");
            }
        }
    }

    #[test]
    fn parse_date_extended_parts() {
        match parse_iso_date("3456-78-34-12") {
            Err(error) => match error {
                IsoDateTimeError::ExtendedDate => {}
                _ => panic!("Must have Err(IsoDateTimeError::ExtendedDate)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::ExtendedDate).");
            }
        }
    }

    #[test]
    fn parse_date_year_length() {
        match parse_iso_date("453") {
            Err(error) => match error {
                IsoDateTimeError::Year => {}
                _ => panic!("Must have Err(IsoDateTimeError::Year)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::Year).");
            }
        }
    }

    #[test]
    fn parse_date_year_length_expanded() {
        match parse_iso_date("-26") {
            Err(error) => match error {
                IsoDateTimeError::Year => {}
                _ => panic!("Must have Err(IsoDateTimeError::Year)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::Year).");
            }
        }
    }

    #[test]
    fn parse_date_month_length() {
        match parse_iso_date("2012-4-23") {
            Err(error) => match error {
                IsoDateTimeError::Month => {}
                _ => panic!("Must have Err(IsoDateTimeError::Month)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::BasicDate).");
            }
        }
    }

    #[test]
    fn parse_date_day_length() {
        match parse_iso_date("1975-06-5") {
            Err(error) => match error {
                IsoDateTimeError::Day => {}
                _ => panic!("Must have Err(IsoDateTimeError::Day)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::Day).");
            }
        }
    }

    #[test]
    fn parse_date_basic() -> Result<(), Box<dyn Error>> {
        let (extended, date_parts, year, month, day) = parse_iso_date("12360715")?;
        assert_eq!(extended, false, "Extended must be false.");
        assert_eq!(date_parts, 3, "Date parts must be 3.");
        assert_eq!(year, 1236, "Year must be 1236.");
        assert_eq!(month, Some(7), "Month must be Some(7).");
        assert_eq!(day, Some(15), "Day must be Some(15).");
        Ok(())
    }

    #[test]
    fn parse_date_basic_without_month_and_day() -> Result<(), Box<dyn Error>> {
        let (extended, date_parts, year, month, day) = parse_iso_date("3752")?;
        assert_eq!(extended, false, "Extended must be false.");
        assert_eq!(date_parts, 1, "Date parts must be 1.");
        assert_eq!(year, 3752, "Year must be 3752.");
        assert_eq!(month, None, "Month must be None.");
        assert_eq!(day, None, "Day must be None.");
        Ok(())
    }

    #[test]
    fn parse_date_extended() -> Result<(), Box<dyn Error>> {
        let (extended, date_parts, year, month, day) = parse_iso_date("0025-10-24")?;
        assert_eq!(extended, true, "Extended must be true.");
        assert_eq!(date_parts, 3, "Date parts must be 3.");
        assert_eq!(year, 25, "Year must be 25.");
        assert_eq!(month, Some(10), "Month must be Some(10).");
        assert_eq!(day, Some(24), "Day must be Some(24).");
        Ok(())
    }

    #[test]
    fn parse_date_extended_without_day() -> Result<(), Box<dyn Error>> {
        let (extended, date_parts, year, month, day) = parse_iso_date("5402-03")?;
        assert_eq!(extended, true, "Extended must be true.");
        assert_eq!(date_parts, 2, "Date parts must be 2.");
        assert_eq!(year, 5402, "Year must be 5402.");
        assert_eq!(month, Some(3), "Month must be Some(3).");
        assert_eq!(day, None, "Day must be None.");
        Ok(())
    }

    #[test]
    fn parse_date_expanded() -> Result<(), Box<dyn Error>> {
        let (extended, date_parts, year, month, day) = parse_iso_date("-41236-03-26")?;
        assert_eq!(extended, true, "Extended must be true.");
        assert_eq!(date_parts, 3, "Date parts must be 3.");
        assert_eq!(year, -41236, "Year must be -41236.");
        assert_eq!(month, Some(3), "Month must be Some(3).");
        assert_eq!(day, Some(26), "Day must be Some(26).");
        Ok(())
    }

    // Positive dates must start with +
    #[test]
    fn parse_date_expanded_without_day() -> Result<(), Box<dyn Error>> {
        let (extended, date_parts, year, month, day) = parse_iso_date("+10236-06")?;
        assert_eq!(extended, true, "Extended must be true.");
        assert_eq!(date_parts, 2, "Date parts must be 2.");
        assert_eq!(year, 10236, "Year must be 10236.");
        assert_eq!(month, Some(6), "Month must be Some(6).");
        assert_eq!(day, None, "Day must be None.");
        Ok(())
    }

    #[test]
    fn parse_date_expanded_without_month_and_day() -> Result<(), Box<dyn Error>> {
        let (extended, date_parts, year, month, day) = parse_iso_date("-271651")?;
        assert_eq!(extended, true, "Extended must be true.");
        assert_eq!(date_parts, 1, "Date parts must be 1.");
        assert_eq!(year, -271651, "Year must be -271651.");
        assert_eq!(month, None, "Month must be None.");
        assert_eq!(day, None, "Day must be None.");
        Ok(())
    }

    // Time tests (treated as local)

    #[test]
    fn parse_time_empty() {
        match parse_iso_time("") {
            Err(error) => match error {
                IsoDateTimeError::Empty => {}
                _ => panic!("Must have Err(IsoDateTimeError::Empty)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::Empty).");
            }
        }
    }

    #[test]
    fn parse_time_decimal() {
        match parse_iso_time("T14.58.56475") {
            Err(error) => match error {
                IsoDateTimeError::Decimal => {}
                _ => panic!("Must have Err(IsoDateTimeError::Decimal)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::Decimal).");
            }
        }
    }

    #[test]
    fn parse_time_extend_parts() {
        match parse_iso_time("T13:25:43:24") {
            Err(error) => match error {
                IsoDateTimeError::ExtendedTime => {}
                _ => panic!("Must have Err(IsoDateTimeError::ExtendedTime)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::ExtendedTime).");
            }
        }
    }

    #[test]
    fn parse_time_basic_length() {
        match parse_iso_time("T234") {
            Err(error) => match error {
                IsoDateTimeError::BasicTime => {}
                _ => panic!("Must have Err(IsoDateTimeError::BasicTime)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::BasicTime).");
            }
        }
    }

    #[test]
    fn parse_time_hour() {
        match parse_iso_time("T3") {
            Err(error) => match error {
                IsoDateTimeError::Hour => {}
                _ => panic!("Must have Err(IsoDateTimeError::Hour)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::Hour).");
            }
        }
    }

    #[test]
    fn parse_time_minute() {
        match parse_iso_time("T12:4") {
            Err(error) => match error {
                IsoDateTimeError::Minute => {}
                _ => panic!("Must have Err(IsoDateTimeError::Minute)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::Minute).");
            }
        }
    }

    #[test]
    fn parse_time_second() {
        match parse_iso_time("T15:23:5") {
            Err(error) => match error {
                IsoDateTimeError::Second => {}
                _ => panic!("Must have Err(IsoDateTimeError::Second)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::Second).");
            }
        }
    }

    #[test]
    fn parse_time_without_t() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("15:24:36.562356")?;
        assert_eq!(extended, true, "Extended must be true.");
        assert_eq!(time_parts, 3, "Time parts must be 3.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, Some(36), "Second must be Some(36).");
        assert_eq!(
            nanosecond,
            Some(562356000),
            "Nanosecond must be Some(562356000)."
        );
        assert_eq!(time_zone, None, "Time zone must be None).");
        Ok(())
    }

    #[test]
    fn parse_time_basic() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T152436.562356")?;
        assert_eq!(extended, false, "Extended must be false.");
        assert_eq!(time_parts, 3, "Time parts must be 3.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, Some(36), "Second must be Some(36).");
        assert_eq!(
            nanosecond,
            Some(562356000),
            "Nanosecond must be Some(562356000)."
        );
        assert_eq!(time_zone, None, "Time zone must be None).");
        Ok(())
    }

    #[test]
    fn parse_time_basic_without_decimal() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T152436")?;
        assert_eq!(extended, false, "Extended must be false.");
        assert_eq!(time_parts, 3, "Time parts must be 3.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, Some(36), "Second must be Some(36).");
        assert_eq!(nanosecond, None, "Nanosecond must be None.");
        assert_eq!(time_zone, None, "Time zone must be None).");
        Ok(())
    }

    #[test]
    fn parse_time_basic_without_second() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T1524.562356")?;
        assert_eq!(extended, false, "Extended must be false.");
        assert_eq!(time_parts, 2, "Time parts must be 2.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, Some(33), "Second must be Some(33).");
        assert_eq!(
            nanosecond,
            Some(741360000),
            "Nanosecond must be Some(741360000)."
        );
        assert_eq!(time_zone, None, "Time zone must be None).");
        Ok(())
    }

    #[test]
    fn parse_time_basic_without_second_decimal() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T1524")?;
        assert_eq!(extended, false, "Extended must be false.");
        assert_eq!(time_parts, 2, "Time parts must be 2.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, None, "Second must be None.");
        assert_eq!(nanosecond, None, "Nanosecond must be None.");
        assert_eq!(time_zone, None, "Time zone must be None).");
        Ok(())
    }

    #[test]
    fn parse_time_basic_without_minute_second() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T15.562356")?;
        assert_eq!(extended, false, "Extended must be false.");
        assert_eq!(time_parts, 1, "Time parts must be 1.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(33), "Minute must be Some(33).");
        assert_eq!(second, Some(44), "Second must be Some(44).");
        assert_eq!(
            nanosecond,
            Some(481600000),
            "Nanosecond must be Some(481600000)."
        );
        assert_eq!(time_zone, None, "Time zone must be None).");
        Ok(())
    }

    #[test]
    fn parse_time_basic_without_minute_second_decimal() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T15")?;
        assert_eq!(extended, false, "Extended must be false.");
        assert_eq!(time_parts, 1, "Time parts must be 1.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, None, "Minute must be None.");
        assert_eq!(second, None, "Second must be None.");
        assert_eq!(nanosecond, None, "Nanosecond must be None.");
        assert_eq!(time_zone, None, "Time zone must be None).");
        Ok(())
    }

    #[test]
    fn parse_time_extended() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T15:24:36.562356")?;
        assert_eq!(extended, true, "Extended must be true.");
        assert_eq!(time_parts, 3, "Time parts must be 3.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, Some(36), "Second must be Some(36).");
        assert_eq!(
            nanosecond,
            Some(562356000),
            "Nanosecond must be Some(562356000)."
        );
        assert_eq!(time_zone, None, "Time zone must be None).");
        Ok(())
    }

    #[test]
    fn parse_time_extended_without_decimal() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T15:24:36")?;
        assert_eq!(extended, true, "Extended must be true.");
        assert_eq!(time_parts, 3, "Time parts must be 3.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, Some(36), "Second must be Some(36).");
        assert_eq!(nanosecond, None, "Nanosecond must be None.");
        assert_eq!(time_zone, None, "Time zone must be None).");
        Ok(())
    }

    #[test]
    fn parse_time_extended_without_second() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T15:24.562356")?;
        assert_eq!(extended, true, "Extended must be true.");
        assert_eq!(time_parts, 2, "Time parts must be 2.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, Some(33), "Second must be Some(33).");
        assert_eq!(
            nanosecond,
            Some(741360000),
            "Nanosecond must be Some(741360000)."
        );
        assert_eq!(time_zone, None, "Time zone must be None).");
        Ok(())
    }

    #[test]
    fn parse_time_extended_without_second_decimal() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T15:24")?;
        assert_eq!(extended, true, "Extended must be true.");
        assert_eq!(time_parts, 2, "Time parts must be 2.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, None, "Second must be None.");
        assert_eq!(nanosecond, None, "Nanosecond must be None.");
        assert_eq!(time_zone, None, "Time zone must be None).");
        Ok(())
    }

    // Time zone tests (excluding local)

    #[test]
    fn parse_time_zone_zulu_extra() {
        match parse_iso_time("T152436Z78") {
            Err(error) => match error {
                IsoDateTimeError::TimeZone => {}
                _ => panic!("Must have Err(IsoDateTimeError::TimeZone)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::TimeZone).");
            }
        }
    }

    #[test]
    fn parse_time_zone_hour() {
        match parse_iso_time("T15:24+2") {
            Err(error) => match error {
                IsoDateTimeError::TimeZoneHour => {}
                _ => panic!("Must have Err(IsoDateTimeError::TimeZoneHour)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::TimeZoneHour).");
            }
        }
    }

    #[test]
    fn parse_time_zone_minute() {
        match parse_iso_time("T15:24:36-02:4") {
            Err(error) => match error {
                IsoDateTimeError::TimeZoneMinute => {}
                _ => panic!("Must have Err(IsoDateTimeError::TimeZoneMinute)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::TimeZoneMinute).");
            }
        }
    }

    #[test]
    fn parse_time_zone_with_seconds() {
        match parse_iso_time("T15:24:36+02:00:25") {
            Err(error) => match error {
                IsoDateTimeError::TimeZone => {}
                _ => panic!("Must have Err(IsoDateTimeError::TimeZone)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::TimeZone).");
            }
        }
    }

    // Format of time and time zone can't be different.
    #[test]
    fn parse_time_and_time_zone_different() {
        match parse_iso_time("T152436+02:00") {
            Err(error) => match error {
                IsoDateTimeError::TimeZoneExtended => {}
                _ => panic!("Must have Err(IsoDateTimeError::TimeZoneExtended)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::TimeZoneExtended).");
            }
        }
    }

    #[test]
    fn parse_time_zone_basic_plus() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T152435+0230")?;
        let (time_zone_hour, time_zone_minute, time_zone_zulu) = time_zone.unwrap();
        assert_eq!(extended, false, "Extended must be false.");
        assert_eq!(time_parts, 3, "Time parts must be 3.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, Some(35), "Second must be Some(35).");
        assert_eq!(nanosecond, None, "Nanosecond must be None.");
        assert_eq!(time_zone_hour, 2, "Time zone hour must be 2.");
        assert_eq!(
            time_zone_minute,
            Some(30),
            "Time zone minute must be Some(30)."
        );
        assert_eq!(time_zone_zulu, false, "Time zone zulu must be false.");
        Ok(())
    }

    #[test]
    fn parse_time_zone_basic_minus() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T152435-0700")?;
        let (time_zone_hour, time_zone_minute, time_zone_zulu) = time_zone.unwrap();
        assert_eq!(extended, false, "Extended must be false.");
        assert_eq!(time_parts, 3, "Time parts must be 3.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, Some(35), "Second must be Some(35).");
        assert_eq!(nanosecond, None, "Nanosecond must be None.");
        assert_eq!(time_zone_hour, -7, "Time zone hour must be -7.");
        assert_eq!(
            time_zone_minute,
            Some(0),
            "Time zone minute must be Some(0)."
        );
        assert_eq!(time_zone_zulu, false, "Time zone zulu must be false.");
        Ok(())
    }

    #[test]
    fn parse_time_zone_basic_zulu() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T152435Z")?;
        let (time_zone_hour, time_zone_minute, time_zone_zulu) = time_zone.unwrap();
        assert_eq!(extended, false, "Extended must be false.");
        assert_eq!(time_parts, 3, "Time parts must be 3.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, Some(35), "Second must be Some(35).");
        assert_eq!(nanosecond, None, "Nanosecond must be None.");
        assert_eq!(time_zone_hour, 0, "Time zone hour must be 0.");
        assert_eq!(time_zone_minute, None, "Time zone minute must be None.");
        assert_eq!(time_zone_zulu, true, "Time zone zulu must be true.");
        Ok(())
    }

    #[test]
    fn parse_time_zone_extended_plus() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T15:24:35+02:30")?;
        let (time_zone_hour, time_zone_minute, time_zone_zulu) = time_zone.unwrap();
        assert_eq!(extended, true, "Extended must be true.");
        assert_eq!(time_parts, 3, "Time parts must be 3.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, Some(35), "Second must be Some(35).");
        assert_eq!(nanosecond, None, "Nanosecond must be None.");
        assert_eq!(time_zone_hour, 2, "Time zone hour must be 2.");
        assert_eq!(
            time_zone_minute,
            Some(30),
            "Time zone minute must be Some(30)."
        );
        assert_eq!(time_zone_zulu, false, "Time zone zulu must be false.");
        Ok(())
    }

    #[test]
    fn parse_time_zone_extended_minus() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T15:24:35-07:00")?;
        let (time_zone_hour, time_zone_minute, time_zone_zulu) = time_zone.unwrap();
        assert_eq!(extended, true, "Extended must be true.");
        assert_eq!(time_parts, 3, "Time parts must be 3.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, Some(35), "Second must be Some(35).");
        assert_eq!(nanosecond, None, "Nanosecond must be None.");
        assert_eq!(time_zone_hour, -7, "Time zone hour must be -7.");
        assert_eq!(
            time_zone_minute,
            Some(0),
            "Time zone minute must be Some(0)."
        );
        assert_eq!(time_zone_zulu, false, "Time zone zulu must be false.");
        Ok(())
    }

    #[test]
    fn parse_time_zone_extended_zulu() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T15:24:35Z")?;
        let (time_zone_hour, time_zone_minute, time_zone_zulu) = time_zone.unwrap();
        assert_eq!(extended, true, "Extended must be true.");
        assert_eq!(time_parts, 3, "Time parts must be 3.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, Some(35), "Second must be Some(35).");
        assert_eq!(nanosecond, None, "Nanosecond must be None.");
        assert_eq!(time_zone_hour, 0, "Time zone hour must be 0.");
        assert_eq!(time_zone_minute, None, "Time zone minute must be None.");
        assert_eq!(time_zone_zulu, true, "Time zone zulu must be true.");
        Ok(())
    }

    #[test]
    fn parse_time_zone_basic_without_hour() -> Result<(), Box<dyn Error>> {
        let (extended, time_parts, hour, minute, second, nanosecond, time_zone) =
            parse_iso_time("T152435+02")?;
        let (time_zone_hour, time_zone_minute, time_zone_zulu) = time_zone.unwrap();
        assert_eq!(extended, false, "Extended must be false.");
        assert_eq!(time_parts, 3, "Time parts must be 3.");
        assert_eq!(hour, 15, "Hour must be 15.");
        assert_eq!(minute, Some(24), "Minute must be Some(24).");
        assert_eq!(second, Some(35), "Second must be Some(35).");
        assert_eq!(nanosecond, None, "Nanosecond must be None.");
        assert_eq!(time_zone_hour, 2, "Time zone hour must be 2.");
        assert_eq!(time_zone_minute, None, "Time zone minute must be None.");
        assert_eq!(time_zone_zulu, false, "Time zone zulu must be false.");
        Ok(())
    }

    // Date-time tests

    #[test]
    fn parse_date_time_only_t() {
        match parse_iso_date_time("T") {
            Err(error) => match error {
                IsoDateTimeError::Empty => {}
                _ => panic!("Must have Err(IsoDateTimeError::Empty)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::Empty).");
            }
        }
    }

    // Format of date and time can't be different.
    #[test]
    fn parse_date_time_formats_different() {
        match parse_iso_date_time("2024-11-06T155025") {
            Err(error) => match error {
                IsoDateTimeError::BasicExtended => {}
                _ => panic!("Must have Err(IsoDateTimeError::BasicExtended)."),
            },
            Ok(_) => {
                panic!("Must have Err(IsoDateTimeError::BasicExtended).");
            }
        }
    }

    #[test]
    fn parse_date_time_zulu() -> Result<(), Box<dyn Error>> {
        let (
            extended,
            date_parts,
            year,
            month,
            day,
            time_parts,
            hour,
            minute,
            second,
            nanosecond,
            time_zone,
        ) = parse_iso_date_time("-41236-05-16T15:24:36.562356Z")?;
        let (time_zone_hour, time_zone_minute, time_zone_zulu) = time_zone.unwrap();
        assert_eq!(extended, true, "Must be true for extended format used.");
        assert_eq!(date_parts, 3, "Date parts must be 3.");
        assert_eq!(time_parts, 3, "Time parts must be 3.");
        assert_eq!(year, Some(-41236), "Year should be Some(-41236).");
        assert_eq!(month, Some(5), "Month should be Some(5).");
        assert_eq!(day, Some(16), "Day should be Some(16).");
        assert_eq!(hour, Some(15), "Hour should be Some(15).");
        assert_eq!(minute, Some(24), "Minute should be Some(24).");
        assert_eq!(second, Some(36), "Second should be Some(36).");
        assert_eq!(
            nanosecond,
            Some(562356000),
            "Nanosecond should be Some(562356000)."
        );
        assert_eq!(time_zone_hour, 0, "Time zone hour must be 0.");
        assert_eq!(time_zone_minute, None, "Time zone minute must be None.");
        assert_eq!(time_zone_zulu, true, "Time zone zulu must be true.");
        Ok(())
    }

    #[test]
    fn parse_local() -> Result<(), Box<dyn Error>> {
        let (
            extended,
            date_parts,
            year,
            month,
            day,
            time_parts,
            hour,
            minute,
            second,
            nanosecond,
            time_zone,
        ) = parse_iso_date_time("2024-11-06T15.5")?;
        assert_eq!(year, Some(2024), "Year should be Some(2024).");
        assert_eq!(month, Some(11), "Month should be Some(11).");
        assert_eq!(day, Some(06), "Day should be Some(06).");
        assert_eq!(hour, Some(15), "Hour should be Some(15).");
        assert_eq!(minute, Some(30), "Minute should be Some(30).");
        assert_eq!(second, None, "Second should be None.");
        assert_eq!(nanosecond, None, "Nanosecond should be None.");
        assert_eq!(time_zone, None, "Time zone should be None.");
        assert_eq!(extended, true, "Must be true for extended format used.");
        assert_eq!(date_parts, 3, "Date parts must be 3.");
        assert_eq!(time_parts, 1, "Time parts must be 1.");
        Ok(())
    }
}
