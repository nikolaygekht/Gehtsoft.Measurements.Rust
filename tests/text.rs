//! Parsing and formatting: ports of the C# `ParseSyntaxTest`, `SpanParseTest`, `FormatTest`,
//! the text parts of `CoreClassesTest`, `TemperatureTest`, `UnitNamesTest` and
//! `ReadmeSampleTest` (invariant culture only), and the serialization round trip.

mod common;

use gehtsoft_measurements::{
    AngularUnit, DistanceUnit, Error, Format, Measurement, TemperatureUnit, Unit, define_units,
};

fn custom_to_base(value: f64) -> f64 {
    (2.0 / value) - 1.0
}

fn custom_from_base(value: f64) -> f64 {
    2.0 / (value + 1.0)
}

define_units! {
    /// C# `Gehtsoft.Measurements.Test.TestUnit`.
    pub enum TestUnit {
        Unit1: "\"" | "u1", 3 => Add(2.0);
        Unit2: "u2", 2 => Subtract(2.0);
        Unit3: "u3", 2 => SubtractFromFactor(2.0);
        Unit4: "u4", 2 => Multiply(2.0);
        Unit5: "u5", 2 => Divide(2.0);
        Unit6: "u6", 2 => DivideFactor(2.0);
        Unit7: "u7", 2 => Multiply(2.0), Add(4.0);
        Unit8: "u8", 2 => Custom(custom_to_base, custom_from_base);
        Unit9: "u9", 2 => Custom(custom_to_base, custom_from_base);
        Unit10: "u10", 2 => Tan;
        Unit11: "u11", 2 => Atan;
        Unit12: "u12", 2 => Negate;
        Base: "n1" | "n2", 5 => Base;
    }
}

define_units! {
    /// C# `ReadmeSampleTest.MyWeightUnit`.
    pub enum MyWeightUnit {
        Gram: "g", 3 => Base;
        Kilogram: "kg", 3 => Multiply(1000.0);
    }
}

type T = Measurement<TestUnit>;

/// The parsed value is exactly `value` (bit for bit) in `unit`.
#[track_caller]
fn assert_parses<U: Unit>(text: &str, value: f64, unit: U) {
    let m: Measurement<U> = text
        .parse()
        .unwrap_or_else(|e| panic!("{text:?} does not parse: {e}"));
    assert_eq!(
        (m.value().to_bits(), m.unit()),
        (value.to_bits(), unit),
        "{text:?} parsed as {m:?}"
    );
}

#[test]
fn exponent_notation_is_parsed() {
    for (text, expected) in [
        ("1e3u2", 1000.0),
        ("1E3u2", 1000.0),
        ("1e-3u2", 0.001),
        ("1.5e2u2", 150.0),
        ("-1e3u2", -1000.0),
        ("1e+3u2", 1000.0),
    ] {
        assert_parses(text, expected, TestUnit::Unit2);
    }
}

#[test]
fn classic_notation_parses() {
    for (text, expected) in [
        ("10.5u2", 10.5),
        ("-10.5u2", -10.5),
        ("+10.5u2", 10.5),
        ("-1,234.5u2", -1234.5),
        ("10 u2", 10.0),
        (" 10u2", 10.0),
        ("0u2", 0.0),
    ] {
        assert_parses(text, expected, TestUnit::Unit2);
    }
}

#[test]
fn invalid_text_is_rejected() {
    for text in [
        "10.5",
        "u2",
        "",
        "x",
        "10.5unknown",
        "10u2junk",
        "abc10u2",
        "1.2.3u2",
        "10u25",
        "10u2 ",
        "--10u2",
        "abc",
        "nonsense",
    ] {
        assert_eq!(
            T::parse(text),
            Err(Error::InvalidMeasurement(text.to_owned())),
            "{text:?}"
        );
    }
}

#[test]
fn the_longest_matching_unit_name_wins() {
    assert_parses("1.5mrad", 1.5, AngularUnit::MRad);
    assert_parses("1.5rad", 1.5, AngularUnit::Radian);
    assert_parses("10mm", 10.0, DistanceUnit::Millimeter);
    assert_parses("10m", 10.0, DistanceUnit::Meter);
    assert_parses("10µm", 10.0, DistanceUnit::Micrometer);
}

#[test]
fn unit_names_holding_digits_are_parsed() {
    assert_parses("2in/100yd", 2.0, AngularUnit::InchesPer100Yards);
    assert_parses("2cm/100m", 2.0, AngularUnit::CmPer100Meters);
}

#[test]
fn alternative_names_are_parsed() {
    assert_parses("50percent", 50.0, AngularUnit::Percent);
    assert_parses("50%", 50.0, AngularUnit::Percent);
}

#[test]
fn core_classes_parse() {
    for (text, value, unit) in [
        ("1\"", 1.0, TestUnit::Unit1),
        ("1.\"", 1.0, TestUnit::Unit1),
        ("1.23\"", 1.23, TestUnit::Unit1),
        ("-1.23\"", -1.23, TestUnit::Unit1),
        ("1,234.23\"", 1234.23, TestUnit::Unit1),
        ("1,234\"", 1234.0, TestUnit::Unit1),
        ("1.5u2", 1.5, TestUnit::Unit2),
        ("+1.5u2", 1.5, TestUnit::Unit2),
        ("1.2345678u2", 1.2345678, TestUnit::Unit2),
    ] {
        assert_parses(text, value, unit);
    }
}

#[test]
fn temperature_parse() {
    assert_parses("36.6C", 36.6, TemperatureUnit::Celsius);
    assert_parses("36.6°C", 36.6, TemperatureUnit::Celsius);
    assert_parses("-36.6°F", -36.6, TemperatureUnit::Fahrenheit);
    assert_parses("366°K", 366.0, TemperatureUnit::Kelvin);
}

#[test]
fn readme_samples() {
    assert_parses("10.5in", 10.5, DistanceUnit::Inch);
    assert_parses("1e3m", 1000.0, DistanceUnit::Meter);
    let line = "range=300yd;";
    assert_parses(&line[6..11], 300.0, DistanceUnit::Yard);

    assert_eq!(
        DistanceUnit::Foot.new(10.0).format(Format::Number(3)),
        "10.000ft"
    );
    assert_eq!(
        DistanceUnit::Yard
            .new(300.0)
            .format(Format::DefaultAccuracy),
        "300.00yd"
    );
    let grams = MyWeightUnit::Kilogram.new(2.0).to(MyWeightUnit::Gram);
    assert_eq!(grams.to_string(), "2000g");
    assert_eq!(grams.format(Format::DefaultAccuracy), "2,000.000g");
}

#[test]
fn core_classes_format() {
    assert_eq!(TestUnit::Unit1.new(1.0).to_string(), "1\"");
    assert_eq!(TestUnit::Unit2.new(1.2345678).to_string(), "1.2345678u2");
    let m = TestUnit::Unit2.new(1.23456789123456);
    assert_eq!(m.format(Format::Full), "1.23456789123456u2");
    let m = TestUnit::Unit2.new(1.2345678);
    assert_eq!(m.format(Format::DefaultAccuracy), "1.23u2");
    assert_eq!(m.format(Format::Number(4)), "1.2346u2");

    // C# `$"{v}"`, `$"{v:ND}"`, `$"{v:N2}"`, `$"{v:N4}"`
    let v = DistanceUnit::Meter.new(1.2345678);
    assert_eq!(format!("{v}"), "1.2345678m");
    assert_eq!(v.format(Format::DefaultAccuracy), "1.2m");
    assert_eq!(format!("{v:.2}"), "1.23m");
    assert_eq!(format!("{v:.4}"), "1.2346m");
}

#[test]
fn display_honours_width_fill_and_alignment() {
    let v = DistanceUnit::Meter.new(1.5);
    assert_eq!(format!("[{v:8}]"), "[1.5m    ]");
    assert_eq!(format!("[{v:>8}]"), "[    1.5m]");
    assert_eq!(format!("[{v:*^8}]"), "[**1.5m**]");
    assert_eq!(format!("[{v:>9.2}]"), "[    1.50m]");
    assert_eq!(format!("[{v:2}]"), "[1.5m]");
}

#[test]
fn default_accuracy_is_resolved_from_the_unit() {
    assert_eq!(
        TestUnit::Base.new(1.5).format(Format::DefaultAccuracy),
        "1.50000n1"
    );
    assert_eq!(
        TestUnit::Unit2.new(1.5).format(Format::DefaultAccuracy),
        "1.50u2"
    );
}

#[test]
fn format_strings() {
    assert_eq!("".parse::<Format>(), Ok(Format::Full));
    assert_eq!("NF".parse::<Format>(), Ok(Format::Full));
    assert_eq!("ND".parse::<Format>(), Ok(Format::DefaultAccuracy));
    assert_eq!("N".parse::<Format>(), Ok(Format::Number(2)));
    assert_eq!("n0".parse::<Format>(), Ok(Format::Number(0)));
    assert_eq!("N100".parse::<Format>(), Ok(Format::Number(100)));
    assert_eq!("F3".parse::<Format>(), Ok(Format::Fixed(3)));
    let exponential = |decimals, lower_case| Format::Exponential {
        decimals,
        lower_case,
    };
    let general = |digits, lower_case| Format::General { digits, lower_case };
    assert_eq!("E".parse::<Format>(), Ok(exponential(6, false)));
    assert_eq!("E0".parse::<Format>(), Ok(exponential(0, false)));
    assert_eq!("e3".parse::<Format>(), Ok(exponential(3, true)));
    assert_eq!("E03".parse::<Format>(), Ok(exponential(3, false)));
    assert_eq!(
        "E999999999".parse::<Format>(),
        Ok(exponential(999_999_999, false))
    );
    assert_eq!("G".parse::<Format>(), Ok(general(0, false)));
    assert_eq!("G0".parse::<Format>(), Ok(general(0, false)));
    assert_eq!("G17".parse::<Format>(), Ok(general(17, false)));
    assert_eq!("g3".parse::<Format>(), Ok(general(3, true)));
    assert_eq!("R".parse::<Format>(), Ok(general(0, false)));
    assert_eq!("r".parse::<Format>(), Ok(general(0, true)));
    // .NET ignores the precision of R
    assert_eq!("R5".parse::<Format>(), Ok(general(0, false)));
    for bad in [
        "nf",
        "X",
        "N-1",
        "N1.5",
        "N1000000000",
        "E1000000000",
        "R1000000000",
        "E+3",
        "G 3",
        "E-1",
        "0.00",
        "#,##0",
        "D",
        "C",
        "P",
        "Z3",
    ] {
        assert_eq!(
            bad.parse::<Format>(),
            Err(Error::InvalidFormat(bad.to_owned())),
            "{bad:?}"
        );
    }

    let m = TestUnit::Unit2.new(-1234.5678);
    assert_eq!(m.format(Format::Full), "-1234.5678u2");
    assert_eq!(m.format(Format::DefaultAccuracy), "-1,234.57u2");
    assert_eq!(m.format(Format::Number(2)), "-1,234.57u2");
    assert_eq!(m.format(Format::Number(0)), "-1,235u2");
    assert_eq!(m.format(Format::Fixed(3)), "-1234.568u2");
    assert_eq!(m.format(exponential(3, false)), "-1.235E+003u2");
    assert_eq!(m.format(exponential(6, true)), "-1.234568e+003u2");
    assert_eq!(m.format(general(3, false)), "-1.23E+03u2");
    assert_eq!(m.format(general(5, true)), "-1234.6u2");
    assert_eq!(m.format(general(0, false)), "-1234.5678u2");
    for format in ["E0", "E3", "e3", "G", "G3", "g3", "G7", "G17", "R", "r"] {
        let text = m.format(format.parse().unwrap());
        let back: Measurement<TestUnit> = text.parse().unwrap();
        assert_eq!(back.unit(), TestUnit::Unit2, "{text}");
        if ["G", "G17", "R", "r"].contains(&format) {
            assert_eq!(back.value().to_bits(), m.value().to_bits(), "{text}");
        }
    }
}

#[test]
fn huge_number_format_reads_back() {
    let m = TestUnit::Unit2.new(f64::MAX);
    let text = m.format(Format::Number(100));
    assert!(
        text.ends_with(&format!("858,368.{}u2", "0".repeat(100))),
        "{text}"
    );
    assert!(text.starts_with("179,769,313,486,231,570,814,527,423,731,704,356,798,070"));
    assert_parses(&text, f64::MAX, TestUnit::Unit2);
}

#[test]
fn special_values_use_the_dotnet_symbols() {
    assert_eq!(
        DistanceUnit::Yard.new(f64::INFINITY).to_string(),
        "Infinityyd"
    );
    assert_eq!(
        DistanceUnit::Yard.new(f64::NEG_INFINITY).to_string(),
        "-Infinityyd"
    );
    assert_eq!(DistanceUnit::Yard.new(f64::NAN).to_string(), "NaNyd");
    assert_eq!(DistanceUnit::Yard.new(-0.0).to_string(), "-0yd");
    assert_parses("Infinityyd", f64::INFINITY, DistanceUnit::Yard);
    assert_parses("-Infinityin", f64::NEG_INFINITY, DistanceUnit::Inch);
    let nan = Measurement::<DistanceUnit>::parse("NaNm").unwrap();
    assert!(nan.value().is_nan());
}

// --- the unit-name half of the C# `UnitNamesTest` and `CoreClassesTest.TestConversion` ---

fn every_name_parses_and_the_primary_name_is_formatted<U: Unit>() {
    for info in U::units() {
        for name in std::iter::once(info.name).chain(info.alternative_name) {
            assert_parses(&format!("123{name}"), 123.0, info.unit);
            assert_parses(&format!("1.25{name}"), 1.25, info.unit);
            assert_parses(&format!("-1.25{name}"), -1.25, info.unit);
        }

        let m = info.unit.new(1.25);
        let by_default = format!("1.25{}", info.name);
        assert_eq!(m.to_string(), by_default);
        assert_eq!(m.format(Format::Full), by_default);
        assert_eq!(m.format(Format::Number(2)), by_default);
        let accuracy = usize::try_from(info.default_accuracy).unwrap();
        assert_eq!(
            m.format(Format::DefaultAccuracy),
            format!("{:.*}{}", accuracy, 1.25, info.name)
        );
        assert_parses(&m.to_string(), 1.25, info.unit);

        let m = info.unit.new(123.0);
        assert!(m.to_string().starts_with("123") && m.to_string().ends_with(info.name));
        assert_parses(&m.to_string(), 123.0, info.unit);
    }
}

#[test]
fn unit_names_parse_and_format() {
    every_name_parses_and_the_primary_name_is_formatted::<TestUnit>();
    common::for_every_kind!(every_name_parses_and_the_primary_name_is_formatted());
}

// --- the serialization round trip: the text form reads back as exactly the same value ---

/// Deterministic pseudo-random `f64`s spread over the whole range (random bit patterns) plus
/// the values formatting tends to get wrong.
fn values() -> Vec<f64> {
    let mut values = vec![
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.1,
        1.0 / 3.0,
        2.0 / 3.0,
        123.456,
        1e-5,
        1e-4,
        9.999999999999999e-5,
        1e14,
        1e15,
        999999999999999.9,
        1234567890123456.8,
        123456789012345680.0,
        1e21,
        1e22,
        1e23,
        f64::MAX,
        -f64::MAX,
        f64::MIN_POSITIVE,
        5e-324,
        -5e-324,
        f64::EPSILON,
        std::f64::consts::PI,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    while values.len() < 3000 {
        // xorshift64*
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        let bits = state.wrapping_mul(0x2545_F491_4F6C_DD1D);
        let value = f64::from_bits(bits);
        if value.is_finite() {
            values.push(value);
            // and a value of an ordinary magnitude with a long mantissa
            values.push(value.abs().log2() * 1.234_567_890_123_456_7);
        }
    }
    values
}

fn text_round_trips<U: Unit>() {
    let values = values();
    for info in U::units() {
        for &value in &values {
            let m = info.unit.new(value);
            let text = m.to_string();
            assert_parses(&text, value, info.unit);

            for format in [Format::DefaultAccuracy, Format::Number(3), Format::Fixed(3)] {
                let text = m.format(format);
                let back = Measurement::<U>::parse(&text)
                    .unwrap_or_else(|e| panic!("{text:?} does not parse: {e}"));
                let decimals = match format {
                    Format::Number(d) | Format::Fixed(d) => d,
                    _ => usize::try_from(info.default_accuracy).unwrap(),
                };
                let rounded: f64 = format!("{value:.decimals$}").parse().unwrap();
                assert_eq!(back.value().to_bits(), rounded.to_bits(), "{text:?}");
                assert_eq!(back.unit(), info.unit);
            }
        }
    }
    let nan = Measurement::<U>::parse(&U::BASE.new(f64::NAN).to_string()).unwrap();
    assert!(nan.value().is_nan());
}

#[test]
fn text_round_trips_for_every_unit() {
    text_round_trips::<TestUnit>();
    common::for_every_kind!(text_round_trips());
}
