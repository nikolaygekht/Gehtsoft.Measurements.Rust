//! Math on measurements (C# `MeasurementMath` and `MeasurementEnumerableExtensions`).
//!
//! - Methods of [`Measurement`]: [`sign`](Measurement::sign), [`abs`](Measurement::abs),
//!   [`sqrt`](Measurement::sqrt), [`pow`](Measurement::pow), [`min`](Measurement::min),
//!   [`max`](Measurement::max), [`clamp`](Measurement::clamp), [`round`](Measurement::round),
//!   [`round_to_default_accuracy`](Measurement::round_to_default_accuracy); for angles
//!   [`sin`](Measurement::sin), [`cos`](Measurement::cos), [`tan`](Measurement::tan),
//!   [`asin`](Measurement::asin), [`acos`](Measurement::acos), [`atan`](Measurement::atan).
//! - Functions that combine kinds (C# overloads get distinct names): [`velocity`],
//!   [`velocity_from_acceleration`], [`acceleration`], [`travel_time`], [`distance_traveled`],
//!   [`distance_traveled_with_acceleration`], [`kinetic_energy`], [`rectangle_area`],
//!   [`rectangular_prism_volume`], [`pressure`], [`power`], [`force`], [`density`], [`weight`],
//!   [`area_density`], [`weight_from_area_density`], [`sectional_density`], [`momentum`],
//!   [`impulse`], [`velocity_from_momentum`].
//!   Durations are `Measurement<TimeUnit>` instead of the C# `TimeSpan` (no 100 ns ticks), so the
//!   C# `TimeSpan` ↔ `Measurement<TimeUnit>` conversions (`ToMeasurement`, `ToTimeSpan`) have no
//!   counterpart here.
//! - Aggregation: `Sum` is implemented for measurements (`iter.sum::<Distance>()`), and
//!   [`AverageExt::average`] averages an iterator. Both accumulate in the unit of the first
//!   element, as C# does.
//!
//! The C# `RecangularPrismVolume` (a misspelled alias) is not ported.

use std::borrow::Borrow;
use std::cmp::Ordering;

use crate::error::Error;
use crate::measurement::Measurement;
use crate::unit::Unit;
use crate::units::{
    AccelerationUnit, AngularUnit, AreaDensityUnit, AreaUnit, DensityUnit, DistanceUnit,
    EnergyUnit, ForceUnit, MomentumUnit, PowerUnit, PressureUnit, RotationalSpeedUnit, TimeUnit,
    TorqueUnit, VelocityUnit, VolumeUnit, WeightUnit,
};

impl Measurement<AngularUnit> {
    /// The sine of the angle (C# `MeasurementMath.Sin`).
    #[inline]
    pub fn sin(self) -> f64 {
        self.value_in(AngularUnit::Radian).sin()
    }

    /// The cosine of the angle (C# `MeasurementMath.Cos`).
    #[inline]
    pub fn cos(self) -> f64 {
        self.value_in(AngularUnit::Radian).cos()
    }

    /// The tangent of the angle (C# `MeasurementMath.Tan`).
    #[inline]
    pub fn tan(self) -> f64 {
        self.value_in(AngularUnit::Radian).tan()
    }

    /// The angle whose tangent is `value`, in radians (C# `MeasurementMath.Atan`).
    #[inline]
    pub fn atan(value: f64) -> Self {
        Measurement::new(value.atan(), AngularUnit::Radian)
    }

    /// The angle whose sine is `value`, in radians (C# `MeasurementMath.Asin`).
    #[inline]
    pub fn asin(value: f64) -> Self {
        Measurement::new(value.asin(), AngularUnit::Radian)
    }

    /// The angle whose cosine is `value`, in radians (C# `MeasurementMath.Acos`).
    #[inline]
    pub fn acos(value: f64) -> Self {
        Measurement::new(value.acos(), AngularUnit::Radian)
    }
}

/// `10^k` for `k` = 0…15, the factors .NET `Math.Round(double, int)` multiplies by.
const POWERS_OF_TEN: [f64; 16] = [
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15,
];

/// The most decimals .NET `Math.Round(double, int)` accepts.
const MAX_ROUNDING_DIGITS: u32 = 15;

/// .NET `Math.Round(double, int)` (`MidpointRounding.ToEven`): values of magnitude below 1e16
/// are multiplied by `10^digits`, rounded half to even and divided back; larger magnitudes,
/// infinities and NaN are returned unchanged.
///
/// The product is rounded to a `f64` first, so a value just below a decimal tie can land on
/// the tie: `2.675` (stored as `2.67499999…`) times 100 is exactly `267.5` and rounds to `2.68`,
/// as in .NET.
fn dotnet_round(value: f64, digits: u32) -> f64 {
    if value.abs() < 1e16 {
        let power10 = POWERS_OF_TEN[digits as usize];
        (value * power10).round_ties_even() / power10
    } else {
        value
    }
}

impl<U: Unit> Measurement<U> {
    /// The sign of the value: `-1` when it is negative, `0` when it is zero, `1` otherwise
    /// (C# `MeasurementMath.Sign`). A NaN gives `1`, as in C#.
    #[inline]
    pub fn sign(self) -> i32 {
        if self.value() < 0.0 {
            -1
        } else if self.value() == 0.0 {
            0
        } else {
            1
        }
    }

    /// The absolute value, in the same unit (C# `MeasurementMath.Abs`).
    #[inline]
    pub fn abs(self) -> Self {
        Measurement::new(self.value().abs(), self.unit())
    }

    /// The square root of the value, in the same unit (C# `MeasurementMath.Sqrt`): the number is
    /// rooted as it is expressed, the unit is not squared.
    #[inline]
    pub fn sqrt(self) -> Self {
        Measurement::new(self.value().sqrt(), self.unit())
    }

    /// The value raised to `exp`, in the same unit (C# `MeasurementMath.Pow`).
    #[inline]
    pub fn pow(self, exp: f64) -> Self {
        Measurement::new(self.value().powf(exp), self.unit())
    }

    /// The smaller of two measurements, compared by their physical value
    /// (C# `MeasurementMath.Min`): `min(1ft, 6in)` is `6in`. On a tie, or when the two cannot
    /// be compared (NaN), `self`.
    #[inline]
    pub fn min(self, other: Self) -> Self {
        match self.partial_cmp(&other) {
            Some(Ordering::Greater) => other,
            _ => self,
        }
    }

    /// The larger of two measurements, compared by their physical value
    /// (C# `MeasurementMath.Max`). On a tie, or when the two cannot be compared (NaN), `self`.
    #[inline]
    pub fn max(self, other: Self) -> Self {
        match self.partial_cmp(&other) {
            Some(Ordering::Less) => other,
            _ => self,
        }
    }

    /// The measurement limited to the range `min`…`max` (C# `MeasurementMath.Clamp`): `min` when
    /// it is below the range, `max` when above, itself otherwise (also when it cannot be
    /// compared, NaN).
    ///
    /// Errors: [`Error::InvalidArgument`] when `min` is above `max` (C# `ArgumentException`).
    pub fn clamp(self, min: Self, max: Self) -> Result<Self, Error> {
        if min.partial_cmp(&max) == Some(Ordering::Greater) {
            return Err(Error::InvalidArgument(format!(
                "the lowest value of the range ({min}) is greater than the highest one ({max})"
            )));
        }
        Ok(match self.partial_cmp(&min) {
            Some(Ordering::Less) => min,
            _ => match self.partial_cmp(&max) {
                Some(Ordering::Greater) => max,
                _ => self,
            },
        })
    }

    /// The value rounded to `digits` decimals as it is expressed, in the same unit (C#
    /// `MeasurementMath.Round(value, digits)`, which is .NET `Math.Round(double, int)`: the value
    /// times `10^digits` rounded half to even, so `2.675` rounds to `2.68` and `0.125` to
    /// `0.12`).
    ///
    /// Errors: [`Error::InvalidArgument`] when `digits` is above 15 (C#
    /// `ArgumentOutOfRangeException`).
    pub fn round(self, digits: u32) -> Result<Self, Error> {
        if digits > MAX_ROUNDING_DIGITS {
            return Err(Error::InvalidArgument(format!(
                "rounding to {digits} decimals: at most {MAX_ROUNDING_DIGITS} are supported"
            )));
        }
        Ok(Measurement::new(
            dotnet_round(self.value(), digits),
            self.unit(),
        ))
    }

    /// The value rounded to the default accuracy of its unit (C# `MeasurementMath.Round(value)`):
    /// `1.23456ft` gives `1.23ft` (a foot has 2 decimals).
    ///
    /// Errors: [`Error::InvalidArgument`] when the unit's default accuracy is above 15 (no
    /// built-in unit has one).
    pub fn round_to_default_accuracy(self) -> Result<Self, Error> {
        self.round(self.unit().default_accuracy())
    }
}

/// The velocity that covers `distance` in `time`, in m/s (C# `MeasurementMath.Velocity(distance,
/// time)`).
pub fn velocity(
    distance: Measurement<DistanceUnit>,
    time: Measurement<TimeUnit>,
) -> Measurement<VelocityUnit> {
    Measurement::new(
        distance.value_in(DistanceUnit::Meter) / time.value_in(TimeUnit::Second),
        VelocityUnit::MetersPerSecond,
    )
}

/// The velocity reached from rest with `acceleration` in `time`, in m/s (C#
/// `MeasurementMath.Velocity(acceleration, time)`).
pub fn velocity_from_acceleration(
    acceleration: Measurement<AccelerationUnit>,
    time: Measurement<TimeUnit>,
) -> Measurement<VelocityUnit> {
    Measurement::new(
        acceleration.value_in(AccelerationUnit::MeterPerSecondSquare)
            * time.value_in(TimeUnit::Second),
        VelocityUnit::MetersPerSecond,
    )
}

/// The acceleration that reaches `velocity` from rest in `time`, in m/s² (C#
/// `MeasurementMath.Acceleration`).
pub fn acceleration(
    velocity: Measurement<VelocityUnit>,
    time: Measurement<TimeUnit>,
) -> Measurement<AccelerationUnit> {
    Measurement::new(
        velocity.value_in(VelocityUnit::MetersPerSecond) / time.value_in(TimeUnit::Second),
        AccelerationUnit::MeterPerSecondSquare,
    )
}

/// The time to cover `distance` at `velocity`, in seconds (C# `MeasurementMath.TravelTime`; C#
/// returns a `TimeSpan`, rounded to its 100 ns ticks, this is the exact quotient).
pub fn travel_time(
    distance: Measurement<DistanceUnit>,
    velocity: Measurement<VelocityUnit>,
) -> Measurement<TimeUnit> {
    Measurement::new(
        distance.value_in(DistanceUnit::Meter) / velocity.value_in(VelocityUnit::MetersPerSecond),
        TimeUnit::Second,
    )
}

/// The distance covered at a constant `velocity` in `time`, in meters (C#
/// `MeasurementMath.DistanceTraveled(velocity, time)`).
pub fn distance_traveled(
    velocity: Measurement<VelocityUnit>,
    time: Measurement<TimeUnit>,
) -> Measurement<DistanceUnit> {
    Measurement::new(
        velocity.value_in(VelocityUnit::MetersPerSecond) * time.value_in(TimeUnit::Second),
        DistanceUnit::Meter,
    )
}

/// The distance covered from rest with a constant `acceleration` in `time`, `a·t²/2`, in meters
/// (C# `MeasurementMath.DistanceTraveled(acceleration, time)`).
pub fn distance_traveled_with_acceleration(
    acceleration: Measurement<AccelerationUnit>,
    time: Measurement<TimeUnit>,
) -> Measurement<DistanceUnit> {
    Measurement::new(
        velocity_from_acceleration(acceleration, time).value_in(VelocityUnit::MetersPerSecond)
            / 2.0
            * time.value_in(TimeUnit::Second),
        DistanceUnit::Meter,
    )
}

/// The kinetic energy `½·m·v²`, in joules (C# `MeasurementMath.KineticEnergy`).
pub fn kinetic_energy(
    weight: Measurement<WeightUnit>,
    velocity: Measurement<VelocityUnit>,
) -> Measurement<EnergyUnit> {
    Measurement::new(
        0.5 * weight.value_in(WeightUnit::Kilogram)
            * velocity.value_in(VelocityUnit::MetersPerSecond).powf(2.0),
        EnergyUnit::Joule,
    )
}

/// The area of a rectangle, in square meters (C# `MeasurementMath.RectangleArea`).
pub fn rectangle_area(
    width: Measurement<DistanceUnit>,
    height: Measurement<DistanceUnit>,
) -> Measurement<AreaUnit> {
    Measurement::new(
        width.value_in(DistanceUnit::Meter) * height.value_in(DistanceUnit::Meter),
        AreaUnit::SquareMeter,
    )
}

/// The volume of a rectangular prism with the base `area` and the `depth`, in cubic meters (C#
/// `MeasurementMath.RectangularPrismVolume`).
pub fn rectangular_prism_volume(
    area: Measurement<AreaUnit>,
    depth: Measurement<DistanceUnit>,
) -> Measurement<VolumeUnit> {
    Measurement::new(
        area.value_in(AreaUnit::SquareMeter) * depth.value_in(DistanceUnit::Meter),
        VolumeUnit::CubicMeter,
    )
}

/// The pressure of a weight on an area, in pounds per square inch (C#
/// `MeasurementMath.Pressure`).
pub fn pressure(
    weight: Measurement<WeightUnit>,
    area: Measurement<AreaUnit>,
) -> Measurement<PressureUnit> {
    Measurement::new(
        weight.value_in(WeightUnit::Pound) / area.value_in(AreaUnit::SquareInch),
        PressureUnit::PoundsPerSquareInch,
    )
}

/// The mechanical power of a torque at a rotational speed, in watts (C#
/// `MeasurementMath.Power`); the speed is taken as an angular velocity in radians per second.
pub fn power(
    torque: Measurement<TorqueUnit>,
    rotational_speed: Measurement<RotationalSpeedUnit>,
) -> Measurement<PowerUnit> {
    Measurement::new(
        torque.value_in(TorqueUnit::NewtonMeter)
            * rotational_speed.value_in(RotationalSpeedUnit::RadianPerSecond),
        PowerUnit::Watt,
    )
}

/// The force that gives a mass an acceleration, in newtons (C# `MeasurementMath.Force`).
pub fn force(
    weight: Measurement<WeightUnit>,
    acceleration: Measurement<AccelerationUnit>,
) -> Measurement<ForceUnit> {
    Measurement::new(
        weight.value_in(WeightUnit::Kilogram)
            * acceleration.value_in(AccelerationUnit::MeterPerSecondSquare),
        ForceUnit::Newton,
    )
}

/// The density of a mass filling a volume, in kilograms per cubic meter (C#
/// `MeasurementMath.Density`).
pub fn density(
    weight: Measurement<WeightUnit>,
    volume: Measurement<VolumeUnit>,
) -> Measurement<DensityUnit> {
    Measurement::new(
        weight.value_in(WeightUnit::Kilogram) / volume.value_in(VolumeUnit::CubicMeter),
        DensityUnit::KilogramPerCubicMeter,
    )
}

/// The mass of a volume of a substance of a density, in kilograms (C#
/// `MeasurementMath.Weight`).
pub fn weight(
    density: Measurement<DensityUnit>,
    volume: Measurement<VolumeUnit>,
) -> Measurement<WeightUnit> {
    Measurement::new(
        density.value_in(DensityUnit::KilogramPerCubicMeter)
            * volume.value_in(VolumeUnit::CubicMeter),
        WeightUnit::Kilogram,
    )
}

/// The area density of a mass spread over an area, in kilograms per square meter (C#
/// `MeasurementMath.AreaDensity`).
pub fn area_density(
    weight: Measurement<WeightUnit>,
    area: Measurement<AreaUnit>,
) -> Measurement<AreaDensityUnit> {
    Measurement::new(
        weight.value_in(WeightUnit::Kilogram) / area.value_in(AreaUnit::SquareMeter),
        AreaDensityUnit::KilogramPerSquareMeter,
    )
}

/// The mass of an area of a material of an area density, in kilograms (C#
/// `MeasurementMath.Weight(areaDensity, area)`).
pub fn weight_from_area_density(
    area_density: Measurement<AreaDensityUnit>,
    area: Measurement<AreaUnit>,
) -> Measurement<WeightUnit> {
    Measurement::new(
        area_density.value_in(AreaDensityUnit::KilogramPerSquareMeter)
            * area.value_in(AreaUnit::SquareMeter),
        WeightUnit::Kilogram,
    )
}

/// The sectional density of a projectile, in pounds per square inch (C#
/// `MeasurementMath.SectionalDensity`).
///
/// The weight divided by the square of the diameter, without the factor π/4 a cross-section
/// area would have: the ballistic convention, the one the ballistic coefficients of the standard
/// drag tables are based on.
pub fn sectional_density(
    weight: Measurement<WeightUnit>,
    diameter: Measurement<DistanceUnit>,
) -> Measurement<AreaDensityUnit> {
    let d = diameter.value_in(DistanceUnit::Inch);
    Measurement::new(
        weight.value_in(WeightUnit::Pound) / (d * d),
        AreaDensityUnit::PoundPerSquareInch,
    )
}

/// The momentum of a mass moving at a velocity, in newton-seconds (C#
/// `MeasurementMath.Momentum`).
pub fn momentum(
    weight: Measurement<WeightUnit>,
    velocity: Measurement<VelocityUnit>,
) -> Measurement<MomentumUnit> {
    Measurement::new(
        weight.value_in(WeightUnit::Kilogram) * velocity.value_in(VelocityUnit::MetersPerSecond),
        MomentumUnit::NewtonSecond,
    )
}

/// The impulse of a constant force acting for a time, in newton-seconds (C#
/// `MeasurementMath.Impulse`).
pub fn impulse(
    force: Measurement<ForceUnit>,
    time: Measurement<TimeUnit>,
) -> Measurement<MomentumUnit> {
    Measurement::new(
        force.value_in(ForceUnit::Newton) * time.value_in(TimeUnit::Second),
        MomentumUnit::NewtonSecond,
    )
}

/// The velocity of a mass that has a momentum, in m/s (C# `MeasurementMath.Velocity(momentum,
/// weight)`).
pub fn velocity_from_momentum(
    momentum: Measurement<MomentumUnit>,
    weight: Measurement<WeightUnit>,
) -> Measurement<VelocityUnit> {
    Measurement::new(
        momentum.value_in(MomentumUnit::NewtonSecond) / weight.value_in(WeightUnit::Kilogram),
        VelocityUnit::MetersPerSecond,
    )
}

/// The sum of measurements (C# `MeasurementEnumerableExtensions.Sum`): accumulated in the unit of
/// the first element (each next one is converted into it); the sum of nothing is a zero of the
/// base unit.
///
/// ```
/// use gehtsoft_measurements::{Distance, DistanceUnit};
///
/// let lengths = [DistanceUnit::Foot.new(1.0), DistanceUnit::Inch.new(6.0)];
/// let total: Distance = lengths.iter().sum();
/// assert_eq!(total.unit(), DistanceUnit::Foot);
/// assert!((total.value_in(DistanceUnit::Inch) - 18.0).abs() < 1e-9);
/// ```
impl<U: Unit> std::iter::Sum for Measurement<U> {
    fn sum<I: Iterator<Item = Self>>(mut iter: I) -> Self {
        match iter.next() {
            None => Measurement::zero(),
            Some(first) => iter.fold(first, |sum, m| sum + m),
        }
    }
}

impl<'a, U: Unit> std::iter::Sum<&'a Measurement<U>> for Measurement<U> {
    fn sum<I: Iterator<Item = &'a Measurement<U>>>(iter: I) -> Self {
        iter.copied().sum()
    }
}

/// The average of an iterator of measurements (C# `MeasurementEnumerableExtensions.Average`).
///
/// ```
/// use gehtsoft_measurements::DistanceUnit;
/// use gehtsoft_measurements::math::AverageExt;
///
/// let lengths = [DistanceUnit::Foot.new(1.0), DistanceUnit::Inch.new(6.0)];
/// let average = lengths.iter().average().unwrap();
/// assert_eq!(average.unit(), DistanceUnit::Foot);
/// assert!((average.value_in(DistanceUnit::Inch) - 9.0).abs() < 1e-9);
/// ```
pub trait AverageExt<U: Unit> {
    /// The average, in the unit of the first element; `None` for an empty iterator (C# throws
    /// `InvalidOperationException`).
    fn average(self) -> Option<Measurement<U>>;
}

impl<U, T, I> AverageExt<U> for I
where
    U: Unit,
    T: Borrow<Measurement<U>>,
    I: Iterator<Item = T>,
{
    fn average(mut self) -> Option<Measurement<U>> {
        let first = *self.next()?.borrow();
        let (sum, count) = self.fold((first, 1_u64), |(sum, count), m| {
            (sum + *m.borrow(), count + 1)
        });
        Some(sum / count as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trigonometry_of_angles() {
        let a = AngularUnit::Degree.new(30.0);
        assert!((a.sin() - 0.5).abs() < 1e-12);
        assert!((AngularUnit::Degree.new(60.0).cos() - 0.5).abs() < 1e-12);
        assert!((AngularUnit::Degree.new(45.0).tan() - 1.0).abs() < 1e-12);
        let atan = Measurement::<AngularUnit>::atan(1.0);
        assert!((atan.value_in(AngularUnit::Degree) - 45.0).abs() < 1e-9);
        assert_eq!(atan.unit(), AngularUnit::Radian);
    }

    #[test]
    fn abs_keeps_the_unit() {
        let m = WeightUnit::Gram.new(-3.5).abs();
        assert_eq!((m.value(), m.unit()), (3.5, WeightUnit::Gram));
    }

    #[test]
    fn kinetic_energy_of_a_bullet() {
        // 168 gr at 2700 ft/s ≈ 2719 ft·lb (C# ReadmeSampleTest: 3686.4 J)
        let e = kinetic_energy(
            WeightUnit::Grain.new(168.0),
            VelocityUnit::FeetPerSecond.new(2700.0),
        );
        assert_eq!(e.unit(), EnergyUnit::Joule);
        assert!((e.value() - 3686.4168).abs() < 1e-3);
    }
}
