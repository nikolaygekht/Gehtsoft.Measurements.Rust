//! Points in time as OLE Automation dates (PLAN0 "Points in time").

use std::fmt::{self, Display};
use std::ops::{Add, Sub};
use std::str::FromStr;

use crate::error::Error;
use crate::measurement::Measurement;
use crate::units::{Time, TimeUnit};

// The constants and the conversions are those of .NET 8 `DateTime` (`DateTime.cs`).
const TICKS_PER_MILLISECOND: i64 = 10_000;
const TICKS_PER_SECOND: i64 = 10_000_000;
const TICKS_PER_DAY: i64 = 864_000_000_000;
const MILLIS_PER_DAY: i64 = 86_400_000;
/// `MILLIS_PER_DAY` as the `f64` .NET multiplies and divides by.
const MILLIS_PER_DAY_F64: f64 = 86_400_000.0;
/// Days from 0001-01-01 to 1899-12-30 (.NET `DaysTo1899`) and to 10000-01-01.
const DAYS_TO_1899: i64 = 693_593;
const DAYS_TO_10000: i64 = 3_652_059;
/// .NET `DoubleDateOffset`: the ticks of 1899-12-30T00:00, the OLE day 0.
const DOUBLE_DATE_OFFSET: i64 = DAYS_TO_1899 * TICKS_PER_DAY;
/// .NET `OADateMinAsTicks`: 0100-01-01T00:00, the earliest date `ToOADate` accepts.
const MIN_TICKS: i64 = (36_524 - 365) * TICKS_PER_DAY;
/// .NET `MaxTicks`: 9999-12-31T23:59:59.9999999.
const MAX_TICKS: i64 = DAYS_TO_10000 * TICKS_PER_DAY - 1;
/// .NET `MaxMillis`, the limit of `AddMilliseconds`.
const MAX_MILLIS: i64 = DAYS_TO_10000 * MILLIS_PER_DAY;
/// .NET `OADateMinAsDouble`/`OADateMaxAsDouble`: valid OLE values are strictly between them.
const MIN_VALUE: f64 = -657_435.0;
const MAX_VALUE: f64 = 2_958_466.0;
/// Days from 0001-01-01 to 1970-01-01 (the origin of the calendar functions below).
const DAYS_TO_1970: i64 = 719_162;
/// The Julian Date of the OLE day 0, 1899-12-30T00:00.
const JULIAN_DATE_OF_OLE_EPOCH: f64 = 2_415_018.5;

/// A point in time as an OLE Automation date — the `Date` of VB6/VBA/Excel/COM and .NET
/// `DateTime.ToOADate()`/`DateTime.FromOADate()`: a number of days since **1899-12-30 00:00**
/// with the time of day in the fraction (2000-01-01 12:00 is `36526.5`). No time zone.
///
/// Stored like a .NET `DateTime`: an `i64` count of 100-nanosecond **ticks** since
/// 0001-01-01T00:00 ([`ticks`](OleDate::ticks) is `DateTime.Ticks`). The OLE value is converted
/// from and to it exactly as .NET 8 `FromOADate`/`ToOADate` do ([`from_value`](OleDate::from_value),
/// [`value`](OleDate::value)), arithmetic with durations is .NET `AddMilliseconds`, and the
/// difference of two dates is .NET `TimeSpan.TotalMilliseconds` — all checked bit for bit
/// against values dumped from .NET 8 (`tests/oledate.rs`, `tools/csharp-compat`).
///
/// ⚠️ Before 1899-12-30 the OLE value is negative, but the fraction still counts the time of day
/// **forward**: `-1.25` is 1899-12-29 **06:00**, `-1.75` is 1899-12-29 18:00, and `-0.25` is
/// the same instant as `0.25`. The raw value is neither ordered nor linear there; comparison,
/// hashing and arithmetic use the ticks.
///
/// The range is **0100-01-01T00:00:00 to 9999-12-31T23:59:59.9999999** (the dates `ToOADate`
/// accepts), proleptic Gregorian calendar. `Default` is the OLE day 0, 1899-12-30T00:00:00
/// (value `0.0`).
///
/// Text form: ISO 8601 without a zone, `2000-01-01T12:00:00`, with the fraction of the second
/// when it is not zero, up to 7 digits with trailing zeros dropped (`2000-01-01T12:00:00.25`,
/// `…:00.0000001`) — the .NET custom format `yyyy-MM-ddTHH:mm:ss.FFFFFFF`. With the `serde`
/// feature that string is also the serialized form.
///
/// ```
/// use gehtsoft_measurements::{OleDate, TimeUnit};
///
/// let noon = OleDate::from_parts(2000, 1, 1, 12, 0, 0, 0)?;
/// assert_eq!(noon.value(), 36526.5);
/// assert_eq!(noon.ticks(), 630_823_248_000_000_000);
/// assert_eq!(noon.to_string(), "2000-01-01T12:00:00");
///
/// let morning = OleDate::from_value(-1.25)?;
/// assert_eq!(morning.to_string(), "1899-12-29T06:00:00");
///
/// let later = (morning + TimeUnit::Hour.new(36.0))?;
/// assert_eq!(later.to_string(), "1899-12-30T18:00:00");
/// assert_eq!(later.value(), 0.75);
/// assert_eq!((later - morning).value_in(TimeUnit::Hour), 36.0);
///
/// let tick = (noon + TimeUnit::Microsecond.new(0.1))?;
/// assert_eq!(tick.to_string(), "2000-01-01T12:00:00.0000001");
///
/// assert_eq!("2000-01-01T12:00:00".parse::<OleDate>()?, noon);
/// assert_eq!(noon.to_julian_date(), 2_451_545.0);
/// # Ok::<(), gehtsoft_measurements::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OleDate {
    /// .NET `DateTime.Ticks`: 100 ns since 0001-01-01T00:00, within `MIN_TICKS..=MAX_TICKS`.
    ticks: i64,
}

impl Default for OleDate {
    /// 1899-12-30T00:00:00, the OLE value `0.0`.
    fn default() -> Self {
        OleDate {
            ticks: DOUBLE_DATE_OFFSET,
        }
    }
}

impl OleDate {
    /// The earliest date, 0100-01-01T00:00:00 (OLE value `-657434.0`).
    pub const MIN: OleDate = OleDate { ticks: MIN_TICKS };
    /// The latest date, 9999-12-31T23:59:59.9999999 (.NET `DateTime.MaxValue`).
    pub const MAX: OleDate = OleDate { ticks: MAX_TICKS };

    /// The date of a .NET `DateTime.Ticks` value (100 ns since 0001-01-01T00:00). Errors
    /// ([`Error::InvalidArgument`]): a value outside [`OleDate::MIN`] … [`OleDate::MAX`], i.e.
    /// before 0100-01-01 (`ToOADate` rejects those) or after 9999-12-31T23:59:59.9999999.
    pub fn from_ticks(ticks: i64) -> Result<Self, Error> {
        if (MIN_TICKS..=MAX_TICKS).contains(&ticks) {
            Ok(OleDate { ticks })
        } else {
            Err(Error::InvalidArgument(
                "the date is outside 0100-01-01T00:00:00…9999-12-31T23:59:59.9999999".to_owned(),
            ))
        }
    }

    /// The .NET `DateTime.Ticks`: 100 ns since 0001-01-01T00:00.
    pub fn ticks(self) -> i64 {
        self.ticks
    }

    /// The date of an OLE Automation value, as .NET `DateTime.FromOADate` reads it
    /// (`DoubleDateToTicks`): the value is rounded to whole milliseconds, half away from zero,
    /// computed as `(long)(value * 86400000.0 ± 0.5)`; a negative value has its fraction counted
    /// forward. So a value read and written back may differ from the original in the last bits.
    ///
    /// Errors ([`Error::InvalidArgument`]): NaN, the value not strictly between `-657435.0`
    /// and `2958466.0` (as in .NET), or a value that rounds out of the range [`OleDate::MIN`]
    /// … [`OleDate::MAX`]. (.NET turns a value within half a millisecond above `-657435.0` into
    /// 0099-12-31, a `DateTime` its own `ToOADate` then rejects; such a value is an error here.)
    pub fn from_value(value: f64) -> Result<Self, Error> {
        // NaN fails too, as in .NET
        if value.is_nan() || value >= MAX_VALUE || value <= MIN_VALUE {
            return Err(Error::InvalidArgument(format!(
                "{value} is not a valid OLE Automation date (must be between -657435 and 2958466)"
            )));
        }
        // the range check above keeps the product well inside i64
        let mut millis =
            (value * MILLIS_PER_DAY_F64 + if value >= 0.0 { 0.5 } else { -0.5 }) as i64;
        // a negative value has the time of day counted forward: -1.25 is -1 day + 6 hours
        if millis < 0 {
            millis -= (millis % MILLIS_PER_DAY) * 2;
        }
        millis += DOUBLE_DATE_OFFSET / TICKS_PER_MILLISECOND;
        Self::from_ticks(millis * TICKS_PER_MILLISECOND)
    }

    /// The OLE Automation value, as .NET `DateTime.ToOADate` computes it (`TicksToOADate`): the
    /// ticks are truncated to whole milliseconds **towards 1899-12-30** (so before that day a
    /// fraction of a millisecond moves the value one millisecond later), then divided by
    /// 86 400 000.
    pub fn value(self) -> f64 {
        // (.NET's special cases for ticks below one day cannot occur in the range)
        let mut millis = (self.ticks - DOUBLE_DATE_OFFSET) / TICKS_PER_MILLISECOND;
        if millis < 0 {
            let fraction = millis % MILLIS_PER_DAY;
            if fraction != 0 {
                millis -= (MILLIS_PER_DAY + fraction) * 2;
            }
        }
        // |millis| < 2^53: exact in f64
        millis as f64 / MILLIS_PER_DAY_F64
    }

    /// The date and time from calendar components: proleptic Gregorian `year` 100…9999,
    /// `month` 1…12, `day` 1…28/29/30/31, `hour` 0…23, `minute` 0…59, `second` 0…59,
    /// `millisecond` 0…999. Anything else is [`Error::InvalidArgument`]. (For a finer time add
    /// a duration or use [`from_ticks`](OleDate::from_ticks).)
    pub fn from_parts(
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        second: u32,
        millisecond: u32,
    ) -> Result<Self, Error> {
        let invalid = |what: &str| {
            Err(Error::InvalidArgument(format!(
                "{what} is out of range in {year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:\
                 {second:02}.{millisecond:03}"
            )))
        };
        if !(100..=9999).contains(&year) {
            return invalid("the year");
        }
        if !(1..=12).contains(&month) {
            return invalid("the month");
        }
        if day < 1 || day > days_in_month(year, month) {
            return invalid("the day");
        }
        if hour > 23 {
            return invalid("the hour");
        }
        if minute > 59 {
            return invalid("the minute");
        }
        if second > 59 {
            return invalid("the second");
        }
        if millisecond > 999 {
            return invalid("the millisecond");
        }
        let days = days_from_civil(i64::from(year), month, day) + DAYS_TO_1970;
        let millis = ((i64::from(hour) * 60 + i64::from(minute)) * 60 + i64::from(second)) * 1000
            + i64::from(millisecond);
        Self::from_ticks(days * TICKS_PER_DAY + millis * TICKS_PER_MILLISECOND)
    }

    /// Midnight of the given day; [`from_parts`](OleDate::from_parts) with a zero time.
    pub fn from_date(year: i32, month: u32, day: u32) -> Result<Self, Error> {
        Self::from_parts(year, month, day, 0, 0, 0, 0)
    }

    fn civil(self) -> (i32, u32, u32) {
        let (year, month, day) = civil_from_days(self.ticks / TICKS_PER_DAY - DAYS_TO_1970);
        // the range of OleDate keeps the year within 100…9999
        (i32::try_from(year).unwrap_or(0), month, day)
    }

    /// The ticks since midnight.
    fn tick_of_day(self) -> i64 {
        self.ticks % TICKS_PER_DAY
    }

    /// A component of the time below 2^32, as `u32`.
    fn part(value: i64) -> u32 {
        u32::try_from(value).unwrap_or(0)
    }

    /// The year, 100…9999.
    pub fn year(self) -> i32 {
        self.civil().0
    }

    /// The month, 1…12.
    pub fn month(self) -> u32 {
        self.civil().1
    }

    /// The day of the month, 1…31.
    pub fn day(self) -> u32 {
        self.civil().2
    }

    /// The hour, 0…23.
    pub fn hour(self) -> u32 {
        Self::part(self.tick_of_day() / (3600 * TICKS_PER_SECOND))
    }

    /// The minute, 0…59.
    pub fn minute(self) -> u32 {
        Self::part(self.tick_of_day() / (60 * TICKS_PER_SECOND) % 60)
    }

    /// The second, 0…59.
    pub fn second(self) -> u32 {
        Self::part(self.tick_of_day() / TICKS_PER_SECOND % 60)
    }

    /// The millisecond, 0…999 (.NET `DateTime.Millisecond`).
    pub fn millisecond(self) -> u32 {
        Self::part(self.ticks / TICKS_PER_MILLISECOND % 1000)
    }

    /// The microsecond within the millisecond, 0…999 (.NET `DateTime.Microsecond`).
    pub fn microsecond(self) -> u32 {
        Self::part(self.ticks / 10 % 1000)
    }

    /// The nanosecond within the microsecond, 0…900 in steps of 100 (.NET
    /// `DateTime.Nanosecond`).
    pub fn nanosecond(self) -> u32 {
        Self::part(self.ticks % 10 * 100)
    }

    /// The day of the week numbered as .NET `DayOfWeek`: 0 = Sunday, 1 = Monday, …, 6 =
    /// Saturday.
    pub fn day_of_week(self) -> u32 {
        // 0001-01-01 was a Monday
        Self::part((self.ticks / TICKS_PER_DAY + 1) % 7)
    }

    /// The date `duration` later (earlier for a negative duration), exactly as .NET 8
    /// `DateTime.AddMilliseconds(duration in ms)`: the whole milliseconds and the fraction are
    /// converted to ticks separately, the fraction **truncated** towards zero to 100 ns (so
    /// `2.675ms`, stored as 2.67499…, adds 26 749 ticks).
    ///
    /// Errors ([`Error::InvalidArgument`]): NaN, a duration of more than 315 537 897 600 000 ms
    /// either way (.NET `MaxMillis`), or a result outside [`OleDate::MIN`] … [`OleDate::MAX`]
    /// (.NET throws `ArgumentOutOfRangeException` in each case, except below 0100-01-01, where
    /// its `ToOADate` throws later). The `+` operator does the same.
    pub fn add_duration(self, duration: Time) -> Result<Self, Error> {
        let millis = duration.value_in(TimeUnit::Millisecond);
        if millis.is_nan() || millis.abs() > MAX_MILLIS as f64 {
            return Err(Error::InvalidArgument(format!(
                "the duration {duration} leaves the range of dates"
            )));
        }
        // .NET `AddUnits`; the check above keeps both products inside i64
        let integral = millis.trunc();
        let fraction = millis - integral;
        let ticks = (integral as i64) * TICKS_PER_MILLISECOND
            + (fraction * TICKS_PER_MILLISECOND as f64) as i64;
        Self::from_ticks(self.ticks + ticks)
    }

    /// The date `duration` earlier: [`add_duration`](OleDate::add_duration) of `-duration`
    /// (.NET `AddMilliseconds(-ms)`). The `-` operator does the same.
    pub fn sub_duration(self, duration: Time) -> Result<Self, Error> {
        self.add_duration(-duration)
    }

    /// The time from `earlier` to `self` (negative when `earlier` is later) in milliseconds,
    /// computed as .NET `TimeSpan.TotalMilliseconds` does, `(double)ticks / 10000` (the tick
    /// count may exceed 2^53, so this is not always the exact quotient). The `-` operator
    /// between two dates does the same. Convert it with [`Measurement::to`] for other units.
    pub fn duration_since(self, earlier: OleDate) -> Time {
        Measurement::new(
            (self.ticks - earlier.ticks) as f64 / TICKS_PER_MILLISECOND as f64,
            TimeUnit::Millisecond,
        )
    }

    /// The astronomical Julian Date (days since 4713-01-01 BC 12:00 UT in the proleptic Julian
    /// calendar), `OLE value + 2415018.5` for dates from 1899-12-30 on. Computed from the
    /// ticks, so it is correct before 1899-12-30 as well, where the OLE value runs backwards
    /// within a day. The calendar of an `OleDate` is proleptic Gregorian, so for dates before
    /// 1582-10-15 the result differs from that of the same historical (Julian-calendar) date;
    /// the time is whatever scale the date is in (UT, TT, local). The resolution of an `f64`
    /// here is about 40 µs.
    pub fn to_julian_date(self) -> f64 {
        (self.ticks - DOUBLE_DATE_OFFSET) as f64 / TICKS_PER_DAY as f64 + JULIAN_DATE_OF_OLE_EPOCH
    }

    /// The date of an astronomical Julian Date, rounded to whole milliseconds (half away from
    /// zero; finer digits are not meaningful at the ≈40 µs resolution of an `f64` Julian Date,
    /// and so a millisecond-aligned date survives the round trip exactly); see
    /// [`to_julian_date`](OleDate::to_julian_date). Errors ([`Error::InvalidArgument`]): NaN,
    /// infinities and dates outside [`OleDate::MIN`] … [`OleDate::MAX`] (JD 1 757 584.5 …
    /// 5 373 484.5).
    pub fn from_julian_date(julian_date: f64) -> Result<Self, Error> {
        let millis = ((julian_date - JULIAN_DATE_OF_OLE_EPOCH) * MILLIS_PER_DAY_F64).round();
        let lowest = ((MIN_TICKS - DOUBLE_DATE_OFFSET) / TICKS_PER_MILLISECOND) as f64;
        let highest = ((MAX_TICKS - DOUBLE_DATE_OFFSET) / TICKS_PER_MILLISECOND) as f64;
        if millis.is_nan() || millis < lowest || millis > highest {
            return Err(Error::InvalidArgument(format!(
                "the Julian Date {julian_date} is outside 0100-01-01…9999-12-31"
            )));
        }
        Self::from_ticks(millis as i64 * TICKS_PER_MILLISECOND + DOUBLE_DATE_OFFSET)
    }
}

/// Days in the month of the proleptic Gregorian calendar.
fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days since 1970-01-01 of a proleptic Gregorian date (H. Hinnant, `days_from_civil`).
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month = i64::from(month);
    let day_of_year =
        (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The proleptic Gregorian date of a number of days since 1970-01-01 (H. Hinnant,
/// `civil_from_days`).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (
        year,
        u32::try_from(month).unwrap_or(1),
        u32::try_from(day).unwrap_or(1),
    )
}

impl Add<Time> for OleDate {
    type Output = Result<OleDate, Error>;

    /// [`OleDate::add_duration`]: `(date + duration)?`.
    fn add(self, duration: Time) -> Self::Output {
        self.add_duration(duration)
    }
}

impl Sub<Time> for OleDate {
    type Output = Result<OleDate, Error>;

    /// [`OleDate::sub_duration`]: `(date - duration)?`.
    fn sub(self, duration: Time) -> Self::Output {
        self.sub_duration(duration)
    }
}

impl Sub for OleDate {
    type Output = Time;

    /// [`OleDate::duration_since`]: the time from `earlier` to `self` in milliseconds.
    fn sub(self, earlier: OleDate) -> Time {
        self.duration_since(earlier)
    }
}

impl TryFrom<f64> for OleDate {
    type Error = Error;

    /// [`OleDate::from_value`].
    fn try_from(value: f64) -> Result<Self, Error> {
        OleDate::from_value(value)
    }
}

impl From<OleDate> for f64 {
    /// [`OleDate::value`].
    fn from(date: OleDate) -> f64 {
        date.value()
    }
}

impl Display for OleDate {
    /// ISO 8601 without a zone, the .NET custom format `yyyy-MM-ddTHH:mm:ss.FFFFFFF`:
    /// `2000-01-01T12:00:00`, and the fraction of the second when it is not zero, up to 7
    /// digits with trailing zeros dropped (`2000-01-01T12:00:00.25`, `…:00.0000001`). Width,
    /// fill and alignment are honoured.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (year, month, day) = self.civil();
        let mut text = format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}",
            self.hour(),
            self.minute(),
            self.second()
        );
        let fraction = self.ticks % TICKS_PER_SECOND;
        if fraction != 0 {
            let digits = format!("{fraction:07}");
            text.push('.');
            text.push_str(digits.trim_end_matches('0'));
        }
        crate::text::write_padded(f, &text)
    }
}

impl FromStr for OleDate {
    type Err = Error;

    /// Reads ISO 8601 without a zone: `yyyy-MM-dd`, optionally followed by `T` (or `t` or a
    /// space) and `HH:mm`, `HH:mm:ss` or `HH:mm:ss.f` with one to seven fraction digits —
    /// `2000-01-01`, `2000-01-01T12:00`, `2000-01-01T12:00:00.25`,
    /// `2000-01-01T12:00:00.1234567`. The year has four digits. Malformed text or a date that
    /// does not exist is [`Error::InvalidArgument`]; so is a zone (`Z`, `+01:00`), which an OLE
    /// date cannot hold.
    fn from_str(text: &str) -> Result<Self, Error> {
        let b = text.as_bytes();
        let invalid = || {
            Error::InvalidArgument(format!(
                "`{text}` is not an ISO 8601 date and time such as 2000-01-01T12:00:00"
            ))
        };
        let number = |from: usize, length: usize| -> Result<u32, Error> {
            let digits = b.get(from..from + length).ok_or_else(invalid)?;
            if digits.iter().all(u8::is_ascii_digit) {
                Ok(digits.iter().fold(0, |n, d| n * 10 + u32::from(d - b'0')))
            } else {
                Err(invalid())
            }
        };
        let expect = |at: usize, separators: &[u8]| -> Result<(), Error> {
            match b.get(at) {
                Some(c) if separators.contains(c) => Ok(()),
                _ => Err(invalid()),
            }
        };

        let year = number(0, 4)?;
        expect(4, b"-")?;
        let month = number(5, 2)?;
        expect(7, b"-")?;
        let day = number(8, 2)?;
        let (mut hour, mut minute, mut second, mut fraction) = (0, 0, 0, 0);
        if b.len() > 10 {
            expect(10, b"Tt ")?;
            hour = number(11, 2)?;
            expect(13, b":")?;
            minute = number(14, 2)?;
            if b.len() > 16 {
                expect(16, b":")?;
                second = number(17, 2)?;
                if b.len() > 19 {
                    expect(19, b".")?;
                    let digits = b.len() - 20;
                    if !(1..=7).contains(&digits) {
                        return Err(invalid());
                    }
                    // ticks: the digits scaled to seven places
                    fraction = number(20, digits)? * 10u32.pow(7 - digits as u32);
                }
            }
        }
        let year = i32::try_from(year).map_err(|_| invalid())?;
        let whole_second = OleDate::from_parts(year, month, day, hour, minute, second, 0)?;
        // below one second: stays within the same second, so within the range
        OleDate::from_ticks(whole_second.ticks + i64::from(fraction))
    }
}

#[cfg(feature = "serde")]
mod serde_support {
    use super::OleDate;
    use serde::de::{self, Deserializer, Visitor};
    use serde::{Deserialize, Serialize, Serializer};
    use std::fmt;

    impl Serialize for OleDate {
        /// The ISO 8601 text, `"2000-01-01T12:00:00"` (see [`Display`](std::fmt::Display)).
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            serializer.collect_str(self)
        }
    }

    impl<'de> Deserialize<'de> for OleDate {
        /// The ISO 8601 text; in self-describing formats such as JSON also a number, read as
        /// the raw OLE Automation value ([`OleDate::from_value`]).
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            if deserializer.is_human_readable() {
                deserializer.deserialize_any(OleDateVisitor)
            } else {
                // binary formats cannot tell a string from a number without a hint
                deserializer.deserialize_str(OleDateVisitor)
            }
        }
    }

    struct OleDateVisitor;

    impl Visitor<'_> for OleDateVisitor {
        type Value = OleDate;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a date and time such as \"2000-01-01T12:00:00\" or an OLE Automation date")
        }

        fn visit_str<E: de::Error>(self, text: &str) -> Result<OleDate, E> {
            text.parse().map_err(E::custom)
        }

        fn visit_f64<E: de::Error>(self, value: f64) -> Result<OleDate, E> {
            OleDate::from_value(value).map_err(E::custom)
        }

        fn visit_i64<E: de::Error>(self, value: i64) -> Result<OleDate, E> {
            // larger magnitudes than f64 holds exactly are out of range anyway
            self.visit_f64(value as f64)
        }

        fn visit_u64<E: de::Error>(self, value: u64) -> Result<OleDate, E> {
            self.visit_f64(value as f64)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_conversion_round_trips_over_the_whole_range() {
        let first = days_from_civil(100, 1, 1);
        let last = days_from_civil(9999, 12, 31);
        let mut expected = (100, 1, 1);
        for days in first..=last {
            let (year, month, day) = civil_from_days(days);
            assert_eq!((year, month, day), expected, "{days}");
            assert_eq!(days_from_civil(year, month, day), days);
            let year = i32::try_from(year).unwrap();
            expected = if day < days_in_month(year, month) {
                (i64::from(year), month, day + 1)
            } else if month < 12 {
                (i64::from(year), month + 1, 1)
            } else {
                (i64::from(year) + 1, 1, 1)
            };
        }
        assert_eq!(days_from_civil(1, 1, 1), -DAYS_TO_1970);
        assert_eq!(days_from_civil(1899, 12, 30) + DAYS_TO_1970, DAYS_TO_1899);
        assert_eq!(days_from_civil(10000, 1, 1) + DAYS_TO_1970, DAYS_TO_10000);
        assert_eq!(
            (days_from_civil(100, 1, 1) + DAYS_TO_1970) * TICKS_PER_DAY,
            MIN_TICKS
        );
    }

    #[test]
    fn range_constants() {
        assert_eq!(OleDate::MIN.to_string(), "0100-01-01T00:00:00");
        assert_eq!(OleDate::MAX.to_string(), "9999-12-31T23:59:59.9999999");
        assert_eq!(OleDate::MIN.value(), -657_434.0);
        assert_eq!(OleDate::MAX.value(), 2_958_465.999_999_988_4);
        assert_eq!(OleDate::default().value(), 0.0);
        assert_eq!(OleDate::default().ticks(), 599_264_352_000_000_000);
        assert_eq!(OleDate::MAX.ticks(), 3_155_378_975_999_999_999);
    }
}
