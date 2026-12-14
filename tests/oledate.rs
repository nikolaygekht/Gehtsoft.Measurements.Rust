//! `OleDate` against .NET 8 `DateTime.FromOADate`/`ToOADate`/`AddMilliseconds`/`Ticks`,
//! `TimeSpan.TotalMilliseconds` and the format `yyyy-MM-ddTHH:mm:ss.FFFFFFF`: the dump
//! `tests/data/oledate.tsv` was written by `tools/csharp-compat` (`cs oledate`, see
//! `tools/csharp-compat/cs/OleDate.cs` for the columns); every number is compared bit for bit.

use gehtsoft_measurements::{Error, OleDate, TimeUnit};

const DUMP: &str = include_str!("data/oledate.tsv");

fn bits(hex: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(hex, 16).unwrap())
}

/// .NET threw: an exception name in the column.
fn threw(column: &str) -> bool {
    column.ends_with("Exception")
}

/// A date .NET produced (`ticks`, its `yyyy-MM-ddTHH:mm:ss.FFFFFFF` text, its `ToOADate` bits).
fn check_date(date: OleDate, ticks: &str, text: &str, back: &str, line: &str) {
    assert_eq!(date.ticks().to_string(), ticks, "{line}");
    assert_eq!(date.to_string(), text, "{line}");
    assert_eq!(date.value().to_bits(), bits(back).to_bits(), "{line}");
    assert_eq!(OleDate::from_ticks(date.ticks()), Ok(date), "{line}");
    // the ISO text reads back as the same date
    assert_eq!(text.parse::<OleDate>(), Ok(date), "{line}");
    // the components agree with the ticks
    let truncated = OleDate::from_parts(
        date.year(),
        date.month(),
        date.day(),
        date.hour(),
        date.minute(),
        date.second(),
        date.millisecond(),
    )
    .unwrap();
    assert_eq!(truncated.ticks(), date.ticks() / 10_000 * 10_000, "{line}");
    let sub_millisecond = i64::from(date.microsecond()) * 10 + i64::from(date.nanosecond()) / 100;
    assert_eq!(truncated.ticks() + sub_millisecond, date.ticks(), "{line}");
    // the Julian Date round trip is exact to the millisecond (rounded to whole milliseconds,
    // the last half millisecond of 9999 becomes 10000-01-01, out of range)
    match OleDate::from_julian_date(date.to_julian_date()) {
        Ok(back) => {
            // half a millisecond of rounding plus the ≈40 µs resolution of the Julian Date
            assert!((back.ticks() - date.ticks()).abs() <= 6_000, "{line}");
            if date.ticks() % 10_000 == 0 {
                assert_eq!(back, date, "{line}");
            }
        }
        Err(_) => assert!(OleDate::MAX.ticks() - date.ticks() < 6_000, "{line}"),
    }
    // the OLE value .NET writes reads back within the millisecond it was truncated to
    let reread = OleDate::from_value(date.value()).unwrap();
    assert!((reread.ticks() - date.ticks()).abs() < 10_000, "{line}");
}

#[test]
fn matches_dotnet_bit_for_bit() {
    let mut counts = [0usize; 4];
    for line in DUMP.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f[0] {
            "value" => {
                // d bits, d, ticks, text, day of week, ToOADate bits
                counts[0] += 1;
                let result = OleDate::from_value(bits(f[1]));
                if threw(f[3]) || threw(f[6]) {
                    assert!(
                        matches!(result, Err(Error::InvalidArgument(_))),
                        "{line}: {result:?}"
                    );
                } else {
                    let date = result.unwrap_or_else(|e| panic!("{line}: {e}"));
                    check_date(date, f[3], f[4], f[6], line);
                    assert_eq!(date.day_of_week().to_string(), f[5], "{line}");
                }
            }
            "date" => {
                // ticks, text, ToOADate bits, day of week
                counts[1] += 1;
                let date = OleDate::from_ticks(f[1].parse().unwrap());
                let parsed: Result<OleDate, _> = f[2].parse();
                // ToOADate throws below 0100-01-01 (except on 0001-01-01, VB's 0.0 quirk)
                if threw(f[3]) || f[2] < "0100" {
                    assert!(
                        matches!(date, Err(Error::InvalidArgument(_))),
                        "{line}: {date:?}"
                    );
                    assert!(parsed.is_err(), "{line}");
                    continue;
                }
                let date = date.unwrap_or_else(|e| panic!("{line}: {e}"));
                check_date(date, f[1], f[2], f[3], line);
                assert_eq!(date.day_of_week().to_string(), f[4], "{line}");
            }
            "add" => {
                // start ticks, ms bits, ms, result ticks, text, ToOADate bits
                counts[2] += 1;
                let start = OleDate::from_ticks(f[1].parse().unwrap()).unwrap();
                let step = TimeUnit::Millisecond.new(bits(f[2]));
                let result = start + step;
                if threw(f[4]) || threw(f[6]) {
                    assert!(
                        matches!(result, Err(Error::InvalidArgument(_))),
                        "{line}: {result:?}"
                    );
                } else {
                    let date = result.unwrap_or_else(|e| panic!("{line}: {e}"));
                    check_date(date, f[4], f[5], f[6], line);
                }
            }
            "diff" => {
                // a ticks, b ticks, (b - a).TotalMilliseconds bits
                counts[3] += 1;
                let a = OleDate::from_ticks(f[1].parse().unwrap()).unwrap();
                let b = OleDate::from_ticks(f[2].parse().unwrap()).unwrap();
                let difference = b - a;
                assert_eq!(difference.unit(), TimeUnit::Millisecond);
                assert_eq!(difference.value().to_bits(), bits(f[3]).to_bits(), "{line}");
                assert_eq!(b.duration_since(a), difference);
                assert_eq!(a.cmp(&b), 0.0.partial_cmp(&difference.value()).unwrap());
            }
            other => panic!("unknown line kind {other:?}"),
        }
    }
    // the dump is complete
    assert!(
        counts.iter().all(|&n| n >= 200),
        "lines per kind: {counts:?}"
    );
}

#[test]
fn the_ole_quirk_before_1899_12_30() {
    let at = |v: f64| OleDate::from_value(v).unwrap();
    assert_eq!(at(-1.25).to_string(), "1899-12-29T06:00:00");
    assert_eq!(at(-1.75).to_string(), "1899-12-29T18:00:00");
    assert!(at(-1.25) < at(-1.75));
    assert_eq!(at(-0.25), at(0.25));
    assert_eq!(at(-0.25).value(), 0.25);
    assert_eq!(at(-0.0).value().to_bits(), 0.0f64.to_bits());
    // a negative fraction that rounds up to a whole day lands two days back, as in .NET
    assert_eq!(at(-1.99999999999).to_string(), "1899-12-28T00:00:00");
    // 1900 is not a leap year (unlike in Excel's 1900 date system)
    assert_eq!(at(60.0).to_string(), "1900-02-28T00:00:00");
    assert_eq!(at(61.0).to_string(), "1900-03-01T00:00:00");
    // 1899-12-30 was a Saturday
    assert_eq!(at(0.0).day_of_week(), 6);
    assert_eq!(at(1.0).day_of_week(), 0);
}

#[test]
fn invalid_values_are_errors() {
    for value in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -657_435.0,
        2_958_466.0,
        1e300,
        -657_434.999_999_999, // .NET: 0099-12-31, which its ToOADate rejects
        2_958_465.999_999_999_5,
    ] {
        assert!(
            matches!(OleDate::from_value(value), Err(Error::InvalidArgument(_))),
            "{value}"
        );
        assert!(OleDate::try_from(value).is_err(), "{value}");
    }
    assert_eq!(f64::from(OleDate::MIN), -657_434.0);
}

#[test]
fn components_are_validated() {
    let ok = |y, mo, d, h, mi, s, ms| OleDate::from_parts(y, mo, d, h, mi, s, ms).is_ok();
    assert!(ok(2000, 2, 29, 0, 0, 0, 0));
    assert!(ok(1600, 2, 29, 23, 59, 59, 999));
    assert!(ok(100, 1, 1, 0, 0, 0, 0));
    assert!(ok(9999, 12, 31, 23, 59, 59, 999));
    for (y, mo, d, h, mi, s, ms) in [
        (99, 12, 31, 23, 59, 59, 999),
        (10000, 1, 1, 0, 0, 0, 0),
        (-1, 1, 1, 0, 0, 0, 0),
        (1900, 2, 29, 0, 0, 0, 0),
        (2001, 2, 29, 0, 0, 0, 0),
        (2000, 4, 31, 0, 0, 0, 0),
        (2000, 0, 1, 0, 0, 0, 0),
        (2000, 13, 1, 0, 0, 0, 0),
        (2000, 1, 0, 0, 0, 0, 0),
        (2000, 1, 32, 0, 0, 0, 0),
        (2000, 1, 1, 24, 0, 0, 0),
        (2000, 1, 1, 0, 60, 0, 0),
        (2000, 1, 1, 0, 0, 60, 0),
        (2000, 1, 1, 0, 0, 0, 1000),
        (2000, 1, 1, u32::MAX, u32::MAX, u32::MAX, u32::MAX),
    ] {
        assert!(
            matches!(
                OleDate::from_parts(y, mo, d, h, mi, s, ms),
                Err(Error::InvalidArgument(_))
            ),
            "{y}-{mo}-{d} {h}:{mi}:{s}.{ms}"
        );
    }
    assert_eq!(OleDate::from_date(2000, 1, 1).unwrap().value(), 36_526.0);
}

#[test]
fn iso_text() {
    let date = OleDate::from_parts(2000, 1, 1, 12, 0, 0, 250).unwrap();
    assert_eq!(date.to_string(), "2000-01-01T12:00:00.25");
    assert_eq!(format!("[{date:>25}]"), "[   2000-01-01T12:00:00.25]");
    // a precision does not cut the text
    assert_eq!(format!("{date:.4}"), "2000-01-01T12:00:00.25");
    let fine = OleDate::from_ticks(date.ticks() + 1_234).unwrap();
    assert_eq!(fine.to_string(), "2000-01-01T12:00:00.2501234");
    assert_eq!(
        (fine.millisecond(), fine.microsecond(), fine.nanosecond()),
        (250, 123, 400)
    );
    for (text, expected) in [
        ("2000-01-01T12:00:00.250", "2000-01-01T12:00:00.25"),
        ("2000-01-01T12:00:00.2500000", "2000-01-01T12:00:00.25"),
        ("2000-01-01T12:00:00.2", "2000-01-01T12:00:00.2"),
        ("2000-01-01T12:00:00.0000001", "2000-01-01T12:00:00.0000001"),
        ("2000-01-01T12:00:00.1234567", "2000-01-01T12:00:00.1234567"),
        ("2000-01-01T12:00:00.000", "2000-01-01T12:00:00"),
        ("2000-01-01t12:00:00.007", "2000-01-01T12:00:00.007"),
        ("2000-01-01 12:00:00", "2000-01-01T12:00:00"),
        ("2000-01-01T12:00", "2000-01-01T12:00:00"),
        ("2000-01-01", "2000-01-01T00:00:00"),
        ("0100-01-01T00:00:00", "0100-01-01T00:00:00"),
        ("9999-12-31T23:59:59.999", "9999-12-31T23:59:59.999"),
        ("9999-12-31T23:59:59.9999999", "9999-12-31T23:59:59.9999999"),
    ] {
        assert_eq!(
            text.parse::<OleDate>().unwrap().to_string(),
            expected,
            "{text}"
        );
    }
    for bad in [
        "",
        "2000",
        "2000-1-1",
        "100-01-01",
        "02000-01-01",
        "0099-12-31",
        "2000-01-01T",
        "2000-01-01T12",
        "2000-01-01T12:00:",
        "2000-01-01T12:00:00.",
        "2000-01-01T12:00:00.12345678",
        "2000-01-01T12:00:00Z",
        "2000-01-01T12:00:00+01:00",
        "2000-01-01T12:00:00.000Z",
        "2000-01-01T24:00:00",
        "2000-02-30",
        "2000/01/01",
        " 2000-01-01",
        "2000-01-01 ",
        "2000-01-01T12:00:0é",
        "２０００-01-01",
        "2000-01-01T12:00:00.-1",
        "+200-01-01",
    ] {
        assert!(
            matches!(bad.parse::<OleDate>(), Err(Error::InvalidArgument(_))),
            "{bad:?}"
        );
    }
}

#[test]
fn arithmetic_with_durations() {
    let date = OleDate::from_parts(2000, 1, 1, 12, 0, 0, 0).unwrap();
    assert_eq!(
        (date + TimeUnit::Day.new(1.5)).unwrap().to_string(),
        "2000-01-03T00:00:00"
    );
    assert_eq!(
        (date - TimeUnit::Minute.new(1.0)).unwrap().to_string(),
        "2000-01-01T11:59:00"
    );
    // fractions of a millisecond are kept to 100 ns, truncated towards zero (.NET
    // AddMilliseconds)
    let add = |ms: f64| (date + TimeUnit::Millisecond.new(ms)).unwrap().ticks() - date.ticks();
    assert_eq!(add(1.5), 15_000);
    assert_eq!(add(2.675), 26_749); // 2.67499999…
    assert_eq!(add(-2.675), -26_749);
    assert_eq!(add(0.00005), 0);
    assert_eq!(add(0.0001), 1);
    assert_eq!(
        add(TimeUnit::Microsecond
            .new(2.5)
            .value_in(TimeUnit::Millisecond)),
        25
    );
    assert_eq!(
        (date + TimeUnit::Millisecond.new(-1.5))
            .unwrap()
            .to_string(),
        "2000-01-01T11:59:59.9985"
    );
    // results outside the range and non-finite durations are errors
    for step in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e300, -1e300] {
        assert!(
            date.add_duration(TimeUnit::Day.new(step)).is_err(),
            "{step}"
        );
    }
    assert!((OleDate::MAX + TimeUnit::Microsecond.new(0.1)).is_err());
    assert!((OleDate::MIN - TimeUnit::Microsecond.new(0.1)).is_err());
    assert!((OleDate::MIN + TimeUnit::Millisecond.new(315_537_897_600_000.0)).is_err());
    assert_eq!(OleDate::from_ticks(OleDate::MAX.ticks() + 1).ok(), None);
    assert_eq!(OleDate::from_ticks(OleDate::MIN.ticks() - 1).ok(), None);
    assert_eq!(OleDate::from_ticks(i64::MIN).ok(), None);
    let span = OleDate::MAX - OleDate::MIN;
    assert_eq!(span.unit(), TimeUnit::Millisecond);
    assert!((OleDate::MIN + span * 1.000_001).is_err());
    // date - date
    let earlier = OleDate::from_value(-1.25).unwrap();
    let later = OleDate::from_value(0.75).unwrap();
    assert_eq!((later - earlier).value_in(TimeUnit::Hour), 36.0);
    assert_eq!((earlier - later).value_in(TimeUnit::Hour), -36.0);
    let tick = OleDate::from_ticks(later.ticks() + 1).unwrap();
    assert_eq!((tick - later).value(), 0.0001);
}

#[test]
fn julian_date() {
    let jd = |y, mo, d, h| {
        OleDate::from_parts(y, mo, d, h, 0, 0, 0)
            .unwrap()
            .to_julian_date()
    };
    // J2000.0
    assert_eq!(jd(2000, 1, 1, 12), 2_451_545.0);
    // the OLE day 0, and a date before it (where the OLE value runs backwards within a day)
    assert_eq!(jd(1899, 12, 30, 0), 2_415_018.5);
    assert_eq!(jd(1899, 12, 29, 6), 2_415_017.75);
    // the Unix epoch, and the start of the Gregorian calendar
    assert_eq!(jd(1970, 1, 1, 0), 2_440_587.5);
    assert_eq!(jd(1582, 10, 15, 0), 2_299_160.5);
    assert_eq!(OleDate::MIN.to_julian_date(), 1_757_584.5);
    assert_eq!(
        OleDate::from_julian_date(2_451_545.0).unwrap().to_string(),
        "2000-01-01T12:00:00"
    );
    assert_eq!(OleDate::from_julian_date(1_757_584.5), Ok(OleDate::MIN));
    for bad in [
        f64::NAN,
        f64::INFINITY,
        0.0,
        1_757_584.4,
        5_373_484.5,
        1e300,
    ] {
        assert!(OleDate::from_julian_date(bad).is_err(), "{bad}");
    }
}

#[test]
fn ordering_and_hashing_follow_the_time() {
    use std::collections::BTreeSet;
    let dates: BTreeSet<OleDate> = [0.75, -1.75, -1.25, 0.25, -0.25, 1.0, -657_434.0]
        .into_iter()
        .map(|v| OleDate::from_value(v).unwrap())
        .collect();
    let values: Vec<f64> = dates.iter().map(|d| d.value()).collect();
    assert_eq!(values, [-657_434.0, -1.25, -1.75, 0.25, 0.75, 1.0]);
}

#[cfg(feature = "serde")]
#[test]
fn serde_uses_the_iso_text() {
    let date = OleDate::from_parts(2000, 1, 1, 12, 0, 0, 250).unwrap();
    let json = serde_json::to_string(&date).unwrap();
    assert_eq!(json, r#""2000-01-01T12:00:00.25""#);
    assert_eq!(serde_json::from_str::<OleDate>(&json).unwrap(), date);
    // a number is read as the raw OLE value
    assert_eq!(
        serde_json::from_str::<OleDate>("36526.5")
            .unwrap()
            .to_string(),
        "2000-01-01T12:00:00"
    );
    assert_eq!(
        serde_json::from_str::<OleDate>("-1").unwrap().to_string(),
        "1899-12-29T00:00:00"
    );
    assert_eq!(
        serde_json::from_str::<OleDate>("2").unwrap().to_string(),
        "1900-01-01T00:00:00"
    );
    for bad in [r#""2000-02-30""#, "1e300", "true", "{}", r#""2000-01-01Z""#] {
        assert!(serde_json::from_str::<OleDate>(bad).is_err(), "{bad}");
    }
}
