//! Port of the C# `MeasurementMathTest`, `CrossDimensionMathTest` and `AggregationTest` (the
//! `double` parts; `DecimalMeasurement` is not ported), plus `round` against .NET 8
//! `Math.Round(double, int)` bit for bit.

// the expected values are those of the C# tests, written out to 14 digits
#![allow(clippy::approx_constant)]

use gehtsoft_measurements::math::{self, AverageExt};
use gehtsoft_measurements::*;

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected} ± {tolerance}, got {actual}"
    );
}

// ---- MeasurementMathTest ----------------------------------------------------------------------

#[test]
fn sin() {
    for (value, expected) in [(45.0, 0.70710678118654), (30.0, 0.5)] {
        let v = AngularUnit::Degree.new(value);
        close(v.sin(), expected, 1e-10);
        close(
            Angle::asin(expected).value_in(AngularUnit::Degree),
            value,
            1e-7,
        );
    }
}

#[test]
fn cos() {
    for (value, expected) in [
        (45.0, 0.70710678118654),
        (30.0, 0.86602540378443),
        (60.0, 0.5),
    ] {
        let v = AngularUnit::Degree.new(value);
        close(v.cos(), expected, 1e-10);
        close(
            Angle::acos(expected).value_in(AngularUnit::Degree),
            value,
            1e-7,
        );
    }
}

#[test]
fn tan() {
    for (value, expected) in [(45.0, 1.0), (30.0, 0.57735026918962)] {
        let v = AngularUnit::Degree.new(value);
        close(v.tan(), expected, 1e-10);
        close(
            Angle::atan(expected).value_in(AngularUnit::Degree),
            value,
            1e-7,
        );
    }
}

#[test]
fn sqrt() {
    for (value, expected) in [(4.0, 2.0), (2.0, 1.41421356237309)] {
        let v = AngularUnit::Degree.new(value).sqrt();
        close(v.value(), expected, 1e-10);
        assert_eq!(v.unit(), AngularUnit::Degree);
    }
}

#[test]
fn abs() {
    for (value, expected) in [(45.0, 45.0), (-30.0, 30.0)] {
        let v = AngularUnit::Degree.new(value).abs();
        close(v.value(), expected, 1e-10);
        assert_eq!(v.unit(), AngularUnit::Degree);
    }
}

#[test]
fn pow() {
    for (value, exp, expected) in [
        (4.0, 2.0, 16.0),
        (1.41421356237309, 2.0, 2.0),
        (2.0, 0.5, 1.41421356237309),
    ] {
        let v = AngularUnit::Degree.new(value).pow(exp);
        close(v.value(), expected, 1e-10);
        assert_eq!(v.unit(), AngularUnit::Degree);
    }
}

#[test]
fn rectangle_area() {
    for (a, b, unit, expected) in [
        (2.0, 3.0, DistanceUnit::Meter, 6.0),
        (2.0, 3.0, DistanceUnit::Foot, 0.557418),
    ] {
        let area = math::rectangle_area(unit.new(a), unit.new(b));
        close(area.value_in(AreaUnit::SquareMeter), expected, 1e-6);
    }
}

#[test]
fn rectangular_prism_volume() {
    for (a, b, c, unit, expected) in [
        (2.0, 3.0, 4.0, DistanceUnit::Meter, 24.0),
        (2.0, 3.0, 4.0, DistanceUnit::Foot, 0.679604),
    ] {
        let area = math::rectangle_area(unit.new(a), unit.new(b));
        let volume = math::rectangular_prism_volume(area, unit.new(c));
        close(volume.value_in(VolumeUnit::CubicMeter), expected, 1e-6);
    }
}

#[test]
fn kinetic_energy() {
    let e = math::kinetic_energy(
        WeightUnit::Kilogram.new(4.0),
        VelocityUnit::MetersPerSecond.new(3.0),
    );
    close(e.value_in(EnergyUnit::Joule), 18.0, 1e-6);
    let e = math::kinetic_energy(
        WeightUnit::Grain.new(55.0),
        VelocityUnit::FeetPerSecond.new(2300.0),
    );
    close(e.value_in(EnergyUnit::FootPound), 645.9287466, 1e-6);
}

#[test]
fn velocity_travel_time_and_distance() {
    for (distance, velocity, time) in [
        (
            DistanceUnit::Meter.new(25.0),
            VelocityUnit::MetersPerSecond.new(5.0),
            5.0,
        ),
        (
            DistanceUnit::Foot.new(25.0),
            VelocityUnit::FeetPerSecond.new(12.5),
            2.0,
        ),
        (
            DistanceUnit::Kilometer.new(10.0),
            VelocityUnit::KilometersPerHour.new(5.0),
            7200.0,
        ),
        (
            DistanceUnit::NauticalMile.new(10.0),
            VelocityUnit::Knot.new(10.0),
            3600.0,
        ),
    ] {
        let seconds = TimeUnit::Second.new(time);
        close(
            math::travel_time(distance, velocity).value_in(TimeUnit::Second),
            time,
            1e-5,
        );
        close(
            math::distance_traveled(velocity, seconds).value_in(distance.unit()),
            distance.value(),
            1e-5,
        );
        close(
            math::velocity(distance, seconds).value_in(velocity.unit()),
            velocity.value(),
            1e-5,
        );
    }
}

#[test]
fn acceleration() {
    let a = AccelerationUnit::MeterPerSecondSquare.new(10.0);
    let t = TimeUnit::Second.new(5.0);
    close(
        math::velocity_from_acceleration(a, t).value_in(VelocityUnit::MetersPerSecond),
        50.0,
        1e-5,
    );
    close(
        math::distance_traveled_with_acceleration(a, t).value_in(DistanceUnit::Meter),
        125.0,
        1e-5,
    );
}

#[test]
fn pressure() {
    let p = math::pressure(WeightUnit::Pound.new(10.0), AreaUnit::SquareInch.new(2.0));
    close(p.value_in(PressureUnit::PoundsPerSquareInch), 5.0, 1e-5);
}

#[test]
fn sign() {
    assert!(AngularUnit::MOA.new(5.0).sign() > 0);
    assert_eq!(AngularUnit::MOA.new(0.0).sign(), 0);
    assert_eq!(AngularUnit::MOA.new(-0.0).sign(), 0);
    assert!(AngularUnit::MOA.new(-5.0).sign() < 0);
    // as in C#: NaN is neither below nor equal to zero
    assert_eq!(AngularUnit::MOA.new(f64::NAN).sign(), 1);
}

// ---- CrossDimensionMathTest -------------------------------------------------------------------

#[test]
fn power_from_torque_and_rotational_speed() {
    let p = math::power(
        TorqueUnit::NewtonMeter.new(100.0),
        RotationalSpeedUnit::RevolutionsPerMinute.new(3000.0),
    );
    assert_eq!(p.unit(), PowerUnit::Watt);
    close(
        p.value(),
        100.0 * 2.0 * std::f64::consts::PI * 3000.0 / 60.0,
        1e-6,
    );
    close(p.value_in(PowerUnit::Kilowatt), 31.4159265, 1e-6);
}

#[test]
fn power_converts_the_input_units() {
    let p = math::power(
        TorqueUnit::FootPoundForce.new(1.0),
        RotationalSpeedUnit::Hertz.new(1.0),
    );
    close(
        p.value(),
        1.3558179483314 * 2.0 * std::f64::consts::PI,
        1e-9,
    );
}

#[test]
fn force_from_mass_and_acceleration() {
    let f = math::force(
        WeightUnit::Kilogram.new(1.0),
        AccelerationUnit::MeterPerSecondSquare.new(1.0),
    );
    assert_eq!(f.unit(), ForceUnit::Newton);
    close(f.value(), 1.0, 1e-12);
}

#[test]
fn force_under_standard_gravity() {
    let f = math::force(
        WeightUnit::Kilogram.new(10.0),
        AccelerationUnit::EarthGravity.new(1.0),
    );
    close(f.value(), 98.0665, 1e-9);
}

#[test]
fn density_from_mass_and_volume() {
    let d = math::density(WeightUnit::Kilogram.new(1.0), VolumeUnit::Liter.new(1.0));
    assert_eq!(d.unit(), DensityUnit::KilogramPerCubicMeter);
    close(d.value(), 1000.0, 1e-9);
    close(d.value_in(DensityUnit::KilogramPerLiter), 1.0, 1e-9);
}

#[test]
fn weight_from_density_and_volume_is_the_inverse_of_density() {
    let density = DensityUnit::KilogramPerCubicMeter.new(1000.0);
    let volume = VolumeUnit::Liter.new(2.0);
    let w = math::weight(density, volume);
    assert_eq!(w.unit(), WeightUnit::Kilogram);
    close(w.value(), 2.0, 1e-9);
    close(math::density(w, volume).value(), density.value(), 1e-9);
}

#[test]
fn acceleration_from_velocity_and_time() {
    let a = math::acceleration(
        VelocityUnit::MetersPerSecond.new(100.0),
        TimeUnit::Second.new(10.0),
    );
    assert_eq!(a.unit(), AccelerationUnit::MeterPerSecondSquare);
    close(a.value(), 10.0, 1e-9);
}

#[test]
fn acceleration_is_the_inverse_of_velocity() {
    let a = AccelerationUnit::MeterPerSecondSquare.new(9.80665);
    let t = TimeUnit::Second.new(3.0);
    let v = math::velocity_from_acceleration(a, t);
    close(
        math::acceleration(v, t).value_in(AccelerationUnit::MeterPerSecondSquare),
        9.80665,
        1e-9,
    );
}

// ---- AggregationTest --------------------------------------------------------------------------

fn mixed() -> [Distance; 3] {
    [
        DistanceUnit::Foot.new(1.0), // 12 in
        DistanceUnit::Inch.new(6.0), //  6 in
        DistanceUnit::Yard.new(1.0), // 36 in
    ]
}

#[test]
fn sum_converts_into_the_unit_of_the_first_element() {
    let sum: Distance = mixed().into_iter().sum();
    assert_eq!(sum.unit(), DistanceUnit::Foot);
    close(sum.value_in(DistanceUnit::Inch), 54.0, 1e-9);
    let by_reference: Distance = mixed().iter().sum();
    assert_eq!(by_reference.value(), sum.value());
}

#[test]
fn sum_of_an_empty_sequence_is_zero_of_the_base_unit() {
    let sum: Distance = std::iter::empty::<Distance>().sum();
    assert_eq!(sum.value(), 0.0);
    assert_eq!(sum.unit(), Distance::base_unit());
}

#[test]
fn average_converts_into_the_unit_of_the_first_element() {
    let average = mixed().iter().average().unwrap();
    assert_eq!(average.unit(), DistanceUnit::Foot);
    close(average.value_in(DistanceUnit::Inch), 18.0, 1e-9);
    assert_eq!(
        mixed().into_iter().average().unwrap().value(),
        average.value()
    );
}

#[test]
fn average_of_an_empty_sequence_is_none() {
    assert!(std::iter::empty::<Distance>().average().is_none());
}

#[test]
fn min_and_max_of_two_measurements_compare_physical_values() {
    let foot = DistanceUnit::Foot.new(1.0);
    let inch = DistanceUnit::Inch.new(6.0);
    assert_eq!(foot.min(inch).unit(), DistanceUnit::Inch);
    assert_eq!(foot.max(inch).unit(), DistanceUnit::Foot);
    // a tie keeps the first
    assert_eq!(
        foot.min(DistanceUnit::Inch.new(12.0)).unit(),
        DistanceUnit::Foot
    );
    // NaN cannot be compared: the first is kept
    let nan = DistanceUnit::Inch.new(f64::NAN);
    assert_eq!(foot.min(nan).unit(), DistanceUnit::Foot);
    assert!(nan.max(foot).value().is_nan());
}

#[test]
fn clamp_limits_to_the_range() {
    let low = DistanceUnit::Inch.new(1.0);
    let high = DistanceUnit::Foot.new(1.0);
    assert_eq!(DistanceUnit::Inch.new(0.5).clamp(low, high).unwrap(), low);
    assert_eq!(DistanceUnit::Yard.new(1.0).clamp(low, high).unwrap(), high);
    let inside = DistanceUnit::Inch.new(6.0);
    assert_eq!(inside.clamp(low, high).unwrap(), inside);
}

#[test]
fn clamp_rejects_an_inverted_range() {
    let low = DistanceUnit::Inch.new(1.0);
    let high = DistanceUnit::Foot.new(1.0);
    assert!(matches!(
        low.clamp(high, low),
        Err(Error::InvalidArgument(_))
    ));
}

#[test]
fn round_keeps_the_unit_and_rounds_the_value_as_expressed() {
    let value = DistanceUnit::Foot.new(1.23456);
    let rounded = value.round(2).unwrap();
    assert_eq!(rounded, DistanceUnit::Foot.new(1.23));
    assert_eq!(rounded.unit(), DistanceUnit::Foot);
    // the default accuracy of a foot is 2 decimal places
    assert_eq!(DistanceUnit::Foot.default_accuracy(), 2);
    assert_eq!(value.round_to_default_accuracy().unwrap(), rounded);
}

#[test]
fn round_rejects_more_than_15_digits() {
    assert!(DistanceUnit::Foot.new(1.0).round(15).is_ok());
    assert!(matches!(
        DistanceUnit::Foot.new(1.0).round(16),
        Err(Error::InvalidArgument(_))
    ));
}

/// `tests/data/dotnet-round.tsv`: .NET 8 `Math.Round(double, int)` for 428 values (ties, values
/// next to decimal ties, random magnitudes, specials) and every digit count 0…15, written by a
/// one-off .NET console (value bits, digits, result bits).
#[test]
fn round_is_dotnet_math_round_bit_for_bit() {
    let data = include_str!("data/dotnet-round.tsv");
    let mut count = 0;
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let fields: Vec<&str> = line.split('\t').collect();
        let value = f64::from_bits(u64::from_str_radix(fields[0], 16).unwrap());
        let digits: u32 = fields[1].parse().unwrap();
        let expected = u64::from_str_radix(fields[2], 16).unwrap();
        let actual = DistanceUnit::Meter
            .new(value)
            .round(digits)
            .unwrap()
            .value();
        assert!(
            actual.to_bits() == expected || (actual.is_nan() && f64::from_bits(expected).is_nan()),
            "Round({value:e}, {digits}): expected {:e}, got {actual:e}",
            f64::from_bits(expected)
        );
        count += 1;
    }
    assert_eq!(count, 428 * 16);
}
