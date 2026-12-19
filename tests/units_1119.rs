//! Port of the C# `Units1119Test`: the units, names and measurement kinds added in C# 1.1.19,
//! checked through known relationships between units rather than by repeating the factors of
//! the declarations.
//!
//! Not ported: the `DecimalMeasurement` checks (there is no decimal measurement here), the
//! `TimeSpan` conversions (`ToMeasurement`, `ToTimeSpan`; durations are `Measurement<TimeUnit>`
//! throughout), and the `UnitAttribute` property test (the table of `define_units!` replaces the
//! attribute; its alternative names are checked in `alternative_names`).

mod common;

use common::assert_approx;
use gehtsoft_measurements::{math, *};

#[track_caller]
fn conversion<U: Unit>(value: f64, unit: U, expected: f64, target: U, accuracy: f64) {
    assert_approx(
        Measurement::new(value, unit).value_in(target),
        expected,
        accuracy,
    );
    assert_approx(
        Measurement::new(expected, target).value_in(unit),
        value,
        accuracy * 1f64.max(value / expected),
    );
}

#[test]
fn conversions() {
    use AngularUnit::*;
    // Force
    conversion(1.0, ForceUnit::Kilonewton, 1000.0, ForceUnit::Newton, 1e-9);
    conversion(
        16.0,
        ForceUnit::OunceForce,
        1.0,
        ForceUnit::PoundForce,
        1e-12,
    );
    // Pressure
    conversion(
        1.0,
        PressureUnit::KilopoundsPerSquareInch,
        1000.0,
        PressureUnit::PoundsPerSquareInch,
        1e-9,
    );
    conversion(
        1.0,
        PressureUnit::Gigapascal,
        1000.0,
        PressureUnit::Megapascal,
        1e-9,
    );
    // Energy
    conversion(
        1.0,
        EnergyUnit::Megajoule,
        1000.0,
        EnergyUnit::Kilojoule,
        1e-9,
    );
    conversion(1.0, EnergyUnit::MWh, 1000.0, EnergyUnit::kWh, 1e-9);
    conversion(
        1e19,
        EnergyUnit::Electronvolt,
        1.602176634,
        EnergyUnit::Joule,
        1e-12,
    );
    // Torque
    conversion(
        1.0,
        TorqueUnit::KilonewtonMeter,
        1000.0,
        TorqueUnit::NewtonMeter,
        1e-9,
    );
    conversion(
        100.0,
        TorqueUnit::NewtonCentimeter,
        1.0,
        TorqueUnit::NewtonMeter,
        1e-12,
    );
    conversion(
        16.0,
        TorqueUnit::OunceForceInch,
        1.0,
        TorqueUnit::InchPoundForce,
        1e-12,
    );
    // Rotational speed
    conversion(
        1.0,
        RotationalSpeedUnit::RevolutionsPerSecond,
        60.0,
        RotationalSpeedUnit::RevolutionsPerMinute,
        1e-9,
    );
    conversion(
        360.0,
        RotationalSpeedUnit::DegreePerSecond,
        1.0,
        RotationalSpeedUnit::RevolutionsPerSecond,
        1e-12,
    );
    // Velocity
    conversion(
        1.0,
        VelocityUnit::KilometersPerSecond,
        3600.0,
        VelocityUnit::KilometersPerHour,
        1e-9,
    );
    conversion(
        60.0,
        VelocityUnit::MetersPerMinute,
        1.0,
        VelocityUnit::MetersPerSecond,
        1e-12,
    );
    conversion(
        10.0,
        VelocityUnit::MillimetersPerSecond,
        1.0,
        VelocityUnit::CentimetersPerSecond,
        1e-12,
    );
    // Weight
    conversion(
        1000.0,
        WeightUnit::Microgram,
        1.0,
        WeightUnit::Milligram,
        1e-12,
    );
    conversion(1.0, WeightUnit::TroyPound, 12.0, WeightUnit::TroyOz, 1e-6);
    conversion(20.0, WeightUnit::Pennyweight, 1.0, WeightUnit::TroyOz, 1e-6);
    conversion(
        1.0,
        WeightUnit::USHundredweight,
        100.0,
        WeightUnit::Pound,
        1e-9,
    );
    conversion(
        20.0,
        WeightUnit::USHundredweight,
        1.0,
        WeightUnit::USTonne,
        1e-12,
    );
    conversion(
        1.0,
        WeightUnit::UKHundredweight,
        112.0,
        WeightUnit::Pound,
        1e-9,
    );
    conversion(
        20.0,
        WeightUnit::UKHundredweight,
        1.0,
        WeightUnit::UKTonne,
        1e-12,
    );
    // Volume
    conversion(
        1.0,
        VolumeUnit::Deciliter,
        100.0,
        VolumeUnit::Milliliter,
        1e-9,
    );
    conversion(
        1.0,
        VolumeUnit::Centiliter,
        10.0,
        VolumeUnit::Milliliter,
        1e-9,
    );
    conversion(1.0, VolumeUnit::Hectoliter, 100.0, VolumeUnit::Liter, 1e-9);
    conversion(
        1000.0,
        VolumeUnit::CubicMillimeter,
        1.0,
        VolumeUnit::CubicCentimeter,
        1e-12,
    );
    // Density
    conversion(
        1.0,
        DensityUnit::GramPerLiter,
        1.0,
        DensityUnit::KilogramPerCubicMeter,
        1e-12,
    );
    // Angular
    conversion(6300.0, Streck, 1.0, Turn, 1e-12);
    // Area density
    use AreaDensityUnit as A;
    conversion(
        1000.0,
        A::GramPerSquareMeter,
        1.0,
        A::KilogramPerSquareMeter,
        1e-12,
    );
    conversion(
        1.0,
        A::GramPerSquareCentimeter,
        10.0,
        A::KilogramPerSquareMeter,
        1e-12,
    );
    conversion(
        1.0,
        A::GramPerSquareMillimeter,
        100.0,
        A::GramPerSquareCentimeter,
        1e-9,
    );
    conversion(
        1.0,
        A::PoundPerSquareInch,
        703.0695796,
        A::KilogramPerSquareMeter,
        1e-6,
    );
    conversion(
        144.0,
        A::PoundPerSquareFoot,
        1.0,
        A::PoundPerSquareInch,
        1e-12,
    );
    conversion(
        1.0,
        A::OuncePerSquareYard,
        33.9057475,
        A::GramPerSquareMeter,
        1e-6,
    );
    // Momentum
    use MomentumUnit as P;
    conversion(1.0, P::KilogramForceSecond, 9.80665, P::NewtonSecond, 1e-12);
    conversion(100_000.0, P::DyneSecond, 1.0, P::NewtonSecond, 1e-12);
    conversion(1.0, P::PoundForceSecond, 4.448222, P::NewtonSecond, 1e-12);
    conversion(
        1.0,
        P::PoundFootPerSecond,
        0.138254954376,
        P::NewtonSecond,
        1e-12,
    );
    // Time
    use TimeUnit as T;
    conversion(1.0, T::Week, 7.0, T::Day, 1e-12);
    conversion(1.0, T::Day, 24.0, T::Hour, 1e-12);
    conversion(1.0, T::Hour, 60.0, T::Minute, 1e-12);
    conversion(1.0, T::Minute, 60.0, T::Second, 1e-12);
    conversion(1.0, T::Second, 1000.0, T::Millisecond, 1e-9);
    conversion(1.0, T::Millisecond, 1000.0, T::Microsecond, 1e-9);
    conversion(1.0, T::Microsecond, 1000.0, T::Nanosecond, 1e-9);
}

#[track_caller]
fn parses_as<U: Unit>(text: &str, value: f64, unit: U) {
    let m: Measurement<U> = text.parse().unwrap_or_else(|e| panic!("{text}: {e:?}"));
    assert_approx(m.value(), value, 1e-12);
    assert_eq!(m.unit(), unit, "{text}");
}

#[test]
fn power_parses_the_si_spelling() {
    parses_as("5W", 5.0, PowerUnit::Watt);
    parses_as("5kW", 5.0, PowerUnit::Kilowatt);
    parses_as("5MW", 5.0, PowerUnit::Megawatt);
    parses_as("5 kW", 5.0, PowerUnit::Kilowatt);
}

#[test]
fn pressure_parses_the_si_spelling() {
    parses_as("101325Pa", 101325.0, PressureUnit::Pascal);
    parses_as("3ksi", 3.0, PressureUnit::KilopoundsPerSquareInch);
}

#[test]
fn energy_parses_every_spelling() {
    parses_as("5Wh", 5.0, EnergyUnit::Wh);
    parses_as("5W·h", 5.0, EnergyUnit::Wh);
    parses_as("5wh", 5.0, EnergyUnit::Wh);
    parses_as("5kWh", 5.0, EnergyUnit::kWh);
    parses_as("5kW·h", 5.0, EnergyUnit::kWh);
    parses_as("5kwh", 5.0, EnergyUnit::kWh);
    parses_as("5MWh", 5.0, EnergyUnit::MWh);
}

#[test]
fn minute_of_angle_parses_as_arcmin() {
    parses_as("30arcmin", 30.0, AngularUnit::MOA);
    parses_as("30moa", 30.0, AngularUnit::MOA);
}

#[test]
fn time_parses() {
    parses_as("5ns", 5.0, TimeUnit::Nanosecond);
    parses_as("5µs", 5.0, TimeUnit::Microsecond);
    parses_as("5us", 5.0, TimeUnit::Microsecond);
    parses_as("5ms", 5.0, TimeUnit::Millisecond);
    parses_as("5s", 5.0, TimeUnit::Second);
    parses_as("5sec", 5.0, TimeUnit::Second);
    parses_as("5min", 5.0, TimeUnit::Minute);
    parses_as("5h", 5.0, TimeUnit::Hour);
    parses_as("5d", 5.0, TimeUnit::Day);
    parses_as("5wk", 5.0, TimeUnit::Week);
    parses_as("1.5e3ms", 1500.0, TimeUnit::Millisecond);
}

#[test]
fn area_density_parses() {
    parses_as("80gsm", 80.0, AreaDensityUnit::GramPerSquareMeter);
    parses_as("80g/m²", 80.0, AreaDensityUnit::GramPerSquareMeter);
    parses_as("0.25lb/in²", 0.25, AreaDensityUnit::PoundPerSquareInch);
}

#[test]
fn momentum_parses() {
    parses_as("3N·s", 3.0, MomentumUnit::NewtonSecond);
    parses_as("3kg·m/s", 3.0, MomentumUnit::NewtonSecond);
    parses_as("3lbf·s", 3.0, MomentumUnit::PoundForceSecond);
}

#[test]
fn aliases_parse_but_the_primary_name_still_formats() {
    assert_eq!("5kW".parse::<Power>().unwrap().to_string(), "5kw");
    assert_eq!("5Pa".parse::<Pressure>().unwrap().to_string(), "5pa");
    assert_eq!("5kWh".parse::<Energy>().unwrap().to_string(), "5kw·h");
}

#[test]
fn rankin_is_replaced_by_rankine() {
    // the C# `[Obsolete] Rankin` is not a unit of the table: not listed, not parsed
    assert!(
        TemperatureUnit::units()
            .iter()
            .all(|info| format!("{:?}", info.unit) != "Rankin")
    );
    assert!(
        TemperatureUnit::units()
            .iter()
            .any(|info| info.unit == TemperatureUnit::Rankine)
    );

    assert_eq!(
        "500°R".parse::<Temperature>().unwrap().unit(),
        TemperatureUnit::Rankine
    );
    assert_eq!(
        "500R".parse::<Temperature>().unwrap().unit(),
        TemperatureUnit::Rankine
    );

    #[allow(deprecated)]
    let rankin = TemperatureUnit::Rankin;
    assert_approx(
        Measurement::new(500.0, rankin).value_in(TemperatureUnit::Rankine),
        500.0,
        1e-9,
    );
    assert_approx(
        Measurement::new(491.67, TemperatureUnit::Rankine).value_in(TemperatureUnit::Celsius),
        0.0,
        1e-9,
    );
}

/// The Rust counterpart of the C# `UnitKeepsEveryAlternativeName`: all alternative names of
/// the table, in order; the first is `alternative_name`.
#[test]
fn alternative_names() {
    assert_eq!(
        MomentumUnit::NewtonSecond.alternative_names(),
        ["N-s", "kg·m/s", "kg-m/s"]
    );
    assert_eq!(MomentumUnit::NewtonSecond.alternative_name(), Some("N-s"));
    assert_eq!(
        MomentumUnit::NewtonSecond
            .info()
            .names()
            .collect::<Vec<_>>(),
        ["N·s", "N-s", "kg·m/s", "kg-m/s"]
    );
    assert!(MomentumUnit::KilogramForceSecond.alternative_names().len() == 1);
    assert!(EnergyUnit::Joule.alternative_names().is_empty());
    assert_eq!(EnergyUnit::Joule.alternative_name(), None);
    assert_eq!(DistanceUnit::Inch.alternative_names(), ["\""]);
    assert_eq!(
        MomentumUnit::from_name("kg-m/s"),
        Some(MomentumUnit::NewtonSecond)
    );
}

#[test]
fn double_time_compares_with_relative_tolerance() {
    // documented limitation: past about 1000 s, one nanosecond is inside the 1e-12 tolerance
    let day = TimeUnit::Day.new(1.0);
    assert!(day + TimeUnit::Nanosecond.new(1.0) == day);

    // while short durations still tell it apart
    let ms = TimeUnit::Millisecond.new(1.0);
    assert!(ms + TimeUnit::Nanosecond.new(1.0) != ms);
}

#[test]
fn area_density_math() {
    let paper = math::area_density(
        WeightUnit::Gram.new(5.0),
        AreaUnit::SquareCentimeter.new(625.0),
    );
    assert_approx(
        paper.value_in(AreaDensityUnit::GramPerSquareMeter),
        80.0,
        1e-9,
    );

    assert_approx(
        math::weight_from_area_density(
            AreaDensityUnit::GramPerSquareMeter.new(80.0),
            AreaUnit::SquareMeter.new(2.0),
        )
        .value_in(WeightUnit::Gram),
        160.0,
        1e-6,
    );
}

#[test]
fn sectional_density_of_a_308_bullet() {
    // a 168 gr .308 bullet: 168 / 7000 / 0.308^2
    let sd = math::sectional_density(WeightUnit::Grain.new(168.0), DistanceUnit::Inch.new(0.308));
    assert_eq!(sd.unit(), AreaDensityUnit::PoundPerSquareInch);
    assert_approx(sd.value(), 168.0 / 7000.0 / (0.308 * 0.308), 1e-12);
    assert_approx(sd.value(), 0.253, 5e-4);

    // the diameter unit does not matter
    assert_approx(
        math::sectional_density(
            WeightUnit::Grain.new(168.0),
            DistanceUnit::Millimeter.new(7.8232),
        )
        .value(),
        sd.value(),
        1e-9,
    );
}

#[test]
fn momentum_math() {
    assert_approx(
        math::momentum(
            WeightUnit::Kilogram.new(2.0),
            VelocityUnit::MetersPerSecond.new(3.0),
        )
        .value_in(MomentumUnit::NewtonSecond),
        6.0,
        1e-9,
    );

    assert_approx(
        math::impulse(ForceUnit::Newton.new(10.0), TimeUnit::Second.new(2.0))
            .value_in(MomentumUnit::NewtonSecond),
        20.0,
        1e-9,
    );

    assert_approx(
        math::impulse(ForceUnit::PoundForce.new(1.0), TimeUnit::Second.new(1.0))
            .value_in(MomentumUnit::PoundForceSecond),
        1.0,
        1e-12,
    );

    assert_approx(
        math::velocity_from_momentum(
            MomentumUnit::NewtonSecond.new(6.0),
            WeightUnit::Kilogram.new(2.0),
        )
        .value_in(VelocityUnit::MetersPerSecond),
        3.0,
        1e-9,
    );
}
