//! Math on measurements: the part of C# `MeasurementMath` the ballistic engine uses (trigonometry
//! of angles, `abs`, kinetic energy). The rest of `MeasurementMath` comes with phase 4.

use crate::measurement::Measurement;
use crate::unit::Unit;
use crate::units::{AngularUnit, EnergyUnit, VelocityUnit, WeightUnit};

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

impl<U: Unit> Measurement<U> {
    /// The absolute value, in the same unit (C# `MeasurementMath.Abs`).
    #[inline]
    pub fn abs(self) -> Self {
        Measurement::new(self.value().abs(), self.unit())
    }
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
