//! Port of the C# per-kind tests added with phase 3: `AccelerationTest`, `AreaTest`,
//! `BSeriesUnitsTest`, `EnergyTest`, `ForceTest`, `GasConsumptionTest`, `PressureTest`,
//! `VelocityTest`, `VolumeTest`, `WeightTest`, and the solid-angle part of `AngularTest`.

// the test data is copied verbatim from the C# tests, approximations of π included
#![allow(clippy::approx_constant)]

mod common;

use common::assert_approx;
use gehtsoft_measurements::*;

#[track_caller]
fn conv<U: Unit>(value: f64, unit: U, expected: f64, target: U, tolerance: f64) {
    assert_approx(
        Measurement::new(value, unit).value_in(target),
        expected,
        tolerance,
    );
}

#[track_caller]
fn parses<U: Unit>(text: &str, value: f64, unit: U) {
    let m: Measurement<U> = text.parse().unwrap();
    assert_approx(m.value(), value, 1e-10);
    assert_eq!(m.unit(), unit, "{text}");
}

#[test]
fn acceleration() {
    use AccelerationUnit::*;
    conv(3.28084, FeetPerSecondSquare, 0.101972, EarthGravity, 1e-5);
    conv(1.0, EarthGravity, 9.80665, MeterPerSecondSquare, 1e-5);
    conv(1.0, EarthGravity, 32.174048, FeetPerSecondSquare, 1e-5);
    conv(1.0, InchesPerSecondSquare, 2.54, Gal, 1e-9);
}

#[test]
fn area() {
    use AreaUnit::*;
    conv(120.0, Acre, 48.56227, Hectare, 1e-5);
    conv(120.0, Acre, 0.48562300014476, SquareKilometer, 1e-5);
    conv(1.0, Ar, 0.01, Hectare, 1e-5);
    conv(1.0, Ar, 100.0, SquareMeter, 1e-5);
}

#[test]
fn b_series_units() {
    conv(1.0, WeightUnit::Stone, 14.0, WeightUnit::Pound, 1e-9);
    conv(1.0, WeightUnit::Gram, 1000.0, WeightUnit::Milligram, 1e-6);
    conv(1.0, WeightUnit::Carat, 0.2, WeightUnit::Gram, 1e-9);
    conv(1.0, WeightUnit::Slug, 14.5939, WeightUnit::Kilogram, 1e-4);

    conv(1.0, DistanceUnit::Furlong, 660.0, DistanceUnit::Foot, 1e-6);
    conv(1.0, DistanceUnit::Fathom, 6.0, DistanceUnit::Foot, 1e-9);
    conv(1.0, DistanceUnit::Hand, 4.0, DistanceUnit::Inch, 1e-9);
    conv(1.0, DistanceUnit::Thou, 0.001, DistanceUnit::Inch, 1e-9);
    conv(
        1.0,
        DistanceUnit::Meter,
        10.0,
        DistanceUnit::Decimeter,
        1e-9,
    );
    conv(
        1.0,
        DistanceUnit::Millimeter,
        1000.0,
        DistanceUnit::Micrometer,
        1e-6,
    );

    conv(
        1.0,
        VelocityUnit::InchesPerSecond,
        0.0254,
        VelocityUnit::MetersPerSecond,
        1e-9,
    );
    conv(
        1.0,
        VelocityUnit::CentimetersPerSecond,
        0.01,
        VelocityUnit::MetersPerSecond,
        1e-9,
    );
    conv(
        60.0,
        VelocityUnit::FeetPerMinute,
        1.0,
        VelocityUnit::FeetPerSecond,
        1e-9,
    );

    conv(
        1.0,
        PressureUnit::Hectopascal,
        100.0,
        PressureUnit::Pascal,
        1e-9,
    );
    conv(
        1.0,
        PressureUnit::Megapascal,
        1_000_000.0,
        PressureUnit::Pascal,
        1e-3,
    );
    conv(
        760.0,
        PressureUnit::Torr,
        1.0,
        PressureUnit::Atmosphere,
        1e-9,
    );

    conv(1.0, EnergyUnit::Kilojoule, 1000.0, EnergyUnit::Joule, 1e-9);
    conv(
        1.0,
        EnergyUnit::Kilocalorie,
        1000.0,
        EnergyUnit::Calorie,
        1e-9,
    );
    conv(
        1.0,
        EnergyUnit::Kilocalorie,
        4184.0,
        EnergyUnit::Joule,
        1e-6,
    );
    conv(1.0, EnergyUnit::Erg, 1e-7, EnergyUnit::Joule, 1e-16);

    conv(1.0, PowerUnit::Kilowatt, 1000.0, PowerUnit::Watt, 1e-9);
    conv(1.0, PowerUnit::Megawatt, 1_000_000.0, PowerUnit::Watt, 1e-3);

    conv(
        1.0,
        VolumeUnit::CubicCentimeter,
        1.0,
        VolumeUnit::Milliliter,
        1e-9,
    );
    conv(1.0, VolumeUnit::OilBarrel, 42.0, VolumeUnit::Gallon, 1e-6);
    conv(1.0, VolumeUnit::Tablespoon, 3.0, VolumeUnit::Teaspoon, 1e-6);
    conv(1.0, VolumeUnit::Cup, 8.0, VolumeUnit::Ounce, 1e-6);

    conv(
        1.0,
        DensityUnit::KilogramPerLiter,
        1000.0,
        DensityUnit::KilogramPerCubicMeter,
        1e-6,
    );

    conv(
        3600.0,
        AngularUnit::ArcSecond,
        1.0,
        AngularUnit::Degree,
        1e-6,
    );
    conv(60.0, AngularUnit::ArcSecond, 1.0, AngularUnit::MOA, 1e-6);

    conv(
        1.0,
        TorqueUnit::KilogramForceMeter,
        9.80665,
        TorqueUnit::NewtonMeter,
        1e-6,
    );
    conv(
        1.0,
        TorqueUnit::FootPoundForce,
        12.0,
        TorqueUnit::InchPoundForce,
        1e-6,
    );

    use RotationalSpeedUnit::*;
    conv(1.0, Hertz, 60.0, RevolutionsPerMinute, 1e-6);
    conv(1.0, Hertz, 6.28318530717958, RadianPerSecond, 1e-6);

    use GasConsumptionUnit::*;
    conv(1.0, KilometersPerLiter, 100.0, LiterPer100Km, 1e-6);
    conv(
        1.0,
        ImperialMilesPerGallon,
        4.54609 / 1.609344 * 100.0,
        LiterPer100Km,
        1e-6,
    );

    conv(
        1.0,
        DensityUnit::PoundsPerGallon,
        453.59237 / 3.785411784,
        DensityUnit::KilogramPerCubicMeter,
        1e-6,
    );
}

// C# `ObsoleteEnumMembers_ExcludedFromListingAndParsing_ButStillConvert`: the obsolete members
// are not ported at all; their replacements are listed and parse.
#[test]
fn replacements_of_the_obsolete_members() {
    let weights: Vec<_> = Measurement::<WeightUnit>::unit_names().collect();
    assert!(weights.contains(&(WeightUnit::Newton, "N")));
    parses("1N", 1.0, WeightUnit::Newton);
    parses("1oz/in³", 1.0, DensityUnit::OuncesPerCubicInch);
    parses("1ps", 1.0, PowerUnit::MetricHorsePower);
    parses("1hp", 1.0, PowerUnit::MechanicalHorsePower);
    parses("1at", 1.0, PressureUnit::TechnicalAtmosphere);
}

#[test]
fn energy() {
    conv(
        5.5,
        EnergyUnit::Joule,
        4.056591821024985,
        EnergyUnit::FootPound,
        1e-10,
    );
    conv(1.0, EnergyUnit::BTU, 1055.05585262, EnergyUnit::Joule, 1e-6);
}

#[test]
fn force() {
    use ForceUnit::*;
    conv(1.0, Newton, 100000.0, Dyne, 1e-5);
    conv(1.0, Newton, 0.10197, KilogramForce, 1e-5);
    conv(1.0, Newton, 0.22481, PoundForce, 1e-5);
    conv(1.0, Newton, 7.23301, Poundal, 1e-5);
    conv(980665.0, Dyne, 2.204622, PoundForce, 1e-5);
}

#[test]
fn gas_consumption() {
    use GasConsumptionUnit::*;
    assert_approx(
        Measurement::convert(5.0, MilesPerGallon, LiterPer100Km),
        47.0429,
        1e-4,
    );
    assert_approx(
        Measurement::convert(12.0, LiterPer100Km, MilesPerGallon),
        19.6012,
        1e-4,
    );
}

#[test]
fn gas_consumption_parse() {
    use GasConsumptionUnit::*;
    parses("8imp.mpg", 8.0, ImperialMilesPerGallon);
    parses("8mpg", 8.0, MilesPerGallon);
    parses("8l/100km", 8.0, LiterPer100Km);
    parses("8l/km", 8.0, LiterPerKm);
}

#[test]
fn pressure() {
    use PressureUnit::*;
    conv(1.0, KiloPascal, 1000.0, Pascal, 1e-5);
    conv(1.0, Atmosphere, 760.0, MillimetersOfMercury, 1e-3);
    conv(
        29.92,
        InchesOfMercury,
        759.96801,
        MillimetersOfMercury,
        1e-3,
    );
    conv(1.0, PoundsPerSquareInch, 0.0689476, Bar, 1e-5);
    conv(15.0, TechnicalAtmosphere, 1470997.5, Pascal, 1e-2);
    conv(1.0, Atmosphere, 1013.25, Millibar, 5e-3);
    conv(1.0, Atmosphere, 10332.2745, MillimetersOfWater, 5e-3);
}

#[test]
fn solid_angle() {
    use SolidAngularUnit::*;
    conv(1.0, SquareDegree, 3.0461742e-4, Steradian, 1e-10);
    conv(1.0, SquareDegree, 3600.0, SquareMinute, 1e-10);
    conv(1.0, Steradian, 11818102.860042277, SquareMinute, 1e-10);
}

// `TimeUnit` (C# 1.1.19; the Rust-only table of 0.1.0 had the base millisecond); the C# tests
// are in `units_1119.rs`.
#[test]
fn time() {
    use TimeUnit::*;
    assert_eq!(TimeUnit::BASE, Nanosecond);
    conv(1.0, Second, 1000.0, Millisecond, 0.0);
    conv(1.0, Hour, 3600.0, Second, 0.0);
    conv(1.0, Day, 24.0, Hour, 0.0);
    conv(90.0, Minute, 1.5, Hour, 1e-15);
    conv(1500.0, Microsecond, 1.5, Millisecond, 0.0);
    conv(1.0, Nanosecond, 1e-6, Millisecond, 1e-21);
    conv(1.25, Second, 1_250_000_000.0, Nanosecond, 1e-6);

    parses("1.5s", 1.5, Second);
    parses("250ms", 250.0, Millisecond);
    parses("3us", 3.0, Microsecond);
    parses("3µs", 3.0, Microsecond);
    parses("40ns", 40.0, Nanosecond);
    parses("2min", 2.0, Minute);
    parses("1h", 1.0, Hour);
    parses("1d", 1.0, Day);

    assert_eq!(
        Second.new(1.23456).format(Format::DefaultAccuracy),
        "1.235s"
    );
    assert_eq!(Millisecond.new(1234.5).to_string(), "1234.5ms");
}

#[test]
fn velocity() {
    use VelocityUnit::*;
    conv(5.0, MilesPerHour, 7.33333333, FeetPerSecond, 1e-5);
    conv(12.0, MetersPerSecond, 43.2, KilometersPerHour, 1e-5);
    conv(12.5, Knot, 21.09762, FeetPerSecond, 1e-5);
    conv(2700.0, FeetPerSecond, 822.96, MetersPerSecond, 1e-5);

    parses("12.5m/s", 12.5, MetersPerSecond);
    parses("12.5mps", 12.5, MetersPerSecond);
    parses("12.5ft/s", 12.5, FeetPerSecond);
    parses("12.5fps", 12.5, FeetPerSecond);
    parses("12.5km/h", 12.5, KilometersPerHour);
    parses("12.5kmph", 12.5, KilometersPerHour);
    parses("12.5mi/h", 12.5, MilesPerHour);
    parses("12.5mph", 12.5, MilesPerHour);
}

#[test]
fn volume() {
    use VolumeUnit::*;
    conv(1.0, CubicFeet, 1728.0, CubicInch, 1e-10);
    conv(1.0, CubicFeet, 0.037037, CubicYard, 1e-5);
    conv(1.0, CubicFeet, 28.31684, Liter, 1e-5);
    conv(1.0, CubicFeet, 0.028316, CubicMeter, 1e-5);
    conv(1.0, CubicFeet, 7.480519, Gallon, 1e-5);

    parses("15.4m³", 15.4, CubicMeter);
    parses("15.4m3", 15.4, CubicMeter);
}

#[test]
fn weight() {
    use WeightUnit::*;
    conv(55.0, Grain, 3.56394, Gram, 1e-5);
    conv(5.0, Kilogram, 5000.0, Gram, 1e-5);
    conv(1.0, Pound, 0.453592, Kilogram, 1e-5);
    conv(1.0, Kilogram, 9.80665, Newton, 1e-5);
    conv(5.0, Ounce, 141.747615, Gram, 1e-5);
    conv(1.0, TroyOz, 31.1034768, Gram, 1e-5);
    conv(1.0, Tonne, 1000.0, Kilogram, 1e-5);
    conv(1.0, USTonne, 2000.0, Pound, 1e-5);
    conv(1.0, UKTonne, 2240.0, Pound, 1e-5);
}
