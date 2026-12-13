//! Port of the C# per-kind conversion tests: `DistanceTest`, `AngularTest` (the `double`
//! part; solid angles come with the other unit kinds) and `TemperatureTest` (parsing comes
//! with the parser).

// the test data is copied verbatim from the C# tests, approximations of π included
#![allow(clippy::approx_constant)]

mod common;

use common::assert_approx;
use gehtsoft_measurements::{AngularUnit, DistanceUnit, Measurement, TemperatureUnit, Unit};

#[test]
fn distance_conversion() {
    use DistanceUnit::*;
    let cases = [
        (1.0, Inch, 2.54, Centimeter),
        (10.0, RussianLine, 1.0, Inch),
        (12.0, Line, 1.0, Inch),
        (1.0, Foot, 12.0, Inch),
        (1.0, Yard, 36.0, Inch),
        (10.0, RussianLine, 2.54, Centimeter),
        (1.0, Millimeter, 0.1, Centimeter),
        (1.0, Millimeter, 0.001, Meter),
        (1760.0, Yard, 1.0, Mile),
        (1.0, NauticalMile, 1852.0, Meter),
        (11.0, Point, 3.88055555556, Millimeter),
        (11.0, Pica, 46.56666666667, Millimeter),
    ];
    for (value, unit, expected, target) in cases {
        assert_approx(
            Measurement::new(value, unit).value_in(target),
            expected,
            1e-10,
        );
    }
}

#[test]
fn angular_conversion() {
    use AngularUnit::*;
    let cases = [
        (360.0, Degree, 6.28318530717958, Radian, 1e-10),
        (1000.0, MRad, 1.0, Radian, 1e-10),
        (30.0, MOA, 0.5, Degree, 1e-10),
        (1.0, MRad, 3.6, InchesPer100Yards, 1e-5),
        (1.0, Mil, 3.5343, InchesPer100Yards, 1e-5),
        (1.0, Thousand, 10.47198, CmPer100Meters, 1e-5),
        (100.0, Percent, 45.0, Degree, 1e-5),
        (50.0, Percent, 26.56505, Degree, 1e-5),
        (26.56505, Degree, 50.0, Percent, 1e-5),
        (1.0, Turn, 360.0, Degree, 1e-5),
        (180.0, Degree, 0.5, Turn, 1e-5),
        (400.0, Gradian, 360.0, Degree, 1e-5),
        (90.0, Degree, 100.0, Gradian, 1e-5),
    ];
    for (value, unit, expected, target, tolerance) in cases {
        assert_approx(
            Measurement::new(value, unit).value_in(target),
            expected,
            tolerance,
        );
    }
}

#[test]
fn temperature_conversion() {
    use TemperatureUnit::*;
    let cases = [
        (50.0, Fahrenheit, 10.0, Celsius),
        (-50.0, Fahrenheit, 227.5944444, Kelvin),
        (38.0, Celsius, 560.07, Rankin),
        (117.0, Fahrenheit, 576.67, Rankin),
        (32.0, Reaumur, 40.0, Celsius),
        (90.0, Delisle, 40.0, Celsius),
        (225.0, Delisle, -50.0, Celsius),
    ];
    for (value, unit, expected, target) in cases {
        assert_approx(
            Measurement::new(value, unit).value_in(target),
            expected,
            1e-5,
        );
        assert_approx(
            Measurement::new(expected, target).value_in(unit),
            value,
            1e-5,
        );
    }
}

#[test]
fn base_units() {
    assert_eq!(DistanceUnit::BASE, DistanceUnit::Inch);
    assert_eq!(AngularUnit::BASE, AngularUnit::Radian);
    assert_eq!(TemperatureUnit::BASE, TemperatureUnit::Fahrenheit);
}

// The unit-table half of the C# `UnitNamesTest` (parsing complete measurements and formatting
// come with the parser and the formatter).
fn every_name_finds_its_unit<U: Unit>() {
    for info in U::units() {
        for name in std::iter::once(info.name).chain(info.alternative_name) {
            assert_eq!(
                Measurement::<U>::parse_unit_name(name),
                Ok(info.unit),
                "{name}"
            );
        }
        assert_eq!(Measurement::<U>::unit_name(info.unit), info.name);
    }
    let listed: Vec<_> = Measurement::<U>::unit_names().collect();
    let expected: Vec<_> = U::units().iter().map(|i| (i.unit, i.name)).collect();
    assert_eq!(listed, expected);
}

#[test]
fn unit_names() {
    every_name_finds_its_unit::<DistanceUnit>();
    every_name_finds_its_unit::<AngularUnit>();
    every_name_finds_its_unit::<TemperatureUnit>();
}

// Every value, converted from every unit to every other unit and back, comes back equal to
// itself (the acceptance criterion for conversions: bit-exact agreement with C# is not
// required, decided 2026-12-13). "Equal" is the library's own equality — relative 1e-12 in the
// base unit — because a plain relative test in the source unit is meaningless for scales with
// an offset: 0 °De is 212 °F, and a round trip legitimately returns -4.7e-14 °De there.
// The values are given in the base unit (none of them zero) and first converted to the source
// unit, so for the angular units they stay inside ±90°, where the `tan`/`atan` units (percent,
// in/100yd, cm/100m) are invertible.
fn conversions_round_trip<U: Unit>(base_values: &[f64]) {
    for &base in base_values {
        for from in U::units().iter().map(|i| i.unit) {
            let value = from.from_base(base);
            for to in U::units().iter().map(|i| i.unit) {
                let there = Measurement::convert(value, from, to);
                let back = Measurement::convert(there, to, from);
                assert!(
                    Measurement::new(back, from) == Measurement::new(value, from),
                    "{value} {from:?} -> {there} {to:?} -> {back} {from:?}"
                );
            }
        }
    }
}

#[test]
fn conversions_round_trip_for_every_unit_pair() {
    conversions_round_trip::<DistanceUnit>(&[1e-6, 0.03, 1.0, 39.37, 1234.5, 6.3e7, -250.0]);
    conversions_round_trip::<AngularUnit>(&[1e-6, 0.001, 0.25, 1.0, 1.5, -0.7]);
    conversions_round_trip::<TemperatureUnit>(&[-400.0, -40.0, 0.5, 59.0, 98.6, 212.0, 5000.0]);
}

#[test]
fn unit_counts_match_csharp() {
    assert_eq!(DistanceUnit::units().len(), 19);
    assert_eq!(AngularUnit::units().len(), 12);
    assert_eq!(TemperatureUnit::units().len(), 6);
}
