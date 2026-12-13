//! The [`Measurement`] value type: port of C# `Measurement<T>` (`Measurement.cs`).

use std::cmp::Ordering;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use crate::error::Error;
use crate::unit::Unit;

/// A value together with the unit it is expressed in.
///
/// The measurement **keeps its unit**: `100yd` stays 100 yards until it is converted
/// explicitly with [`to`](Self::to) or read in another unit with [`value_in`](Self::value_in).
///
/// - `+`/`-` convert the right operand into the unit of the left one; the result is in the
///   unit of the left operand.
/// - `*`/`/` by `f64` scale the value; `measurement / measurement` is the dimensionless ratio.
/// - `==`, `<`, … compare in the base unit with the C# relative tolerance (see
///   [`PartialOrd`](#impl-PartialOrd-for-Measurement<U>)), so `1yd == 36in`. Because the tolerance is not
///   transitive, the type is deliberately **not** `Eq`, `Ord` or `Hash`.
///
/// ```
/// use gehtsoft_measurements::{DistanceUnit, Measurement};
///
/// let a = Measurement::new(1.0, DistanceUnit::Yard);
/// let b = DistanceUnit::Foot.new(1.5);
/// let sum = a + b;
/// assert_eq!(sum.unit(), DistanceUnit::Yard);
/// assert_eq!(sum.value(), 1.5);
/// assert!(a == DistanceUnit::Inch.new(36.0));
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Measurement<U: Unit> {
    value: f64,
    unit: U,
}

impl<U: Unit> Measurement<U> {
    /// Creates a measurement.
    #[inline]
    pub const fn new(value: f64, unit: U) -> Self {
        Measurement { value, unit }
    }

    /// Zero in the base unit (C# `Measurement<T>.ZERO`).
    #[inline]
    pub const fn zero() -> Self {
        Measurement::new(0.0, U::BASE)
    }

    /// The base unit of the kind (C# `Measurement<T>.BaseUnit`).
    #[inline]
    pub const fn base_unit() -> U {
        U::BASE
    }

    /// The numeric value, in [`unit`](Self::unit).
    #[inline]
    pub const fn value(self) -> f64 {
        self.value
    }

    /// The unit the value is expressed in.
    #[inline]
    pub const fn unit(self) -> U {
        self.unit
    }

    /// The value converted to another unit (C# `In`).
    #[inline]
    pub fn value_in(self, unit: U) -> f64 {
        Self::convert(self.value, self.unit, unit)
    }

    /// The measurement converted to another unit (C# `To`).
    #[inline]
    pub fn to(self, unit: U) -> Self {
        Measurement::new(self.value_in(unit), unit)
    }

    /// Converts a value from one unit to another (C# `Convert`): the value itself when the
    /// units are the same, otherwise `from → base → to`.
    #[inline]
    pub fn convert(value: f64, from: U, to: U) -> f64 {
        if from == to {
            return value;
        }
        to.from_base(from.to_base(value))
    }

    /// Converts a value in `unit` to the base unit (C# `Measurement<T>.ToBase`).
    #[inline]
    pub fn to_base(value: f64, unit: U) -> f64 {
        unit.to_base(value)
    }

    /// Converts a value in the base unit to `unit` (C# `Measurement<T>.FromBase`).
    #[inline]
    pub fn from_base(value: f64, unit: U) -> f64 {
        unit.from_base(value)
    }

    /// All units of the kind with their primary names, in declaration order
    /// (C# `GetUnitNames`).
    pub fn unit_names() -> impl Iterator<Item = (U, &'static str)> {
        U::units().iter().map(|info| (info.unit, info.name))
    }

    /// The primary name of a unit (C# `GetUnitName`).
    #[inline]
    pub fn unit_name(unit: U) -> &'static str {
        unit.name()
    }

    /// The default number of digits after the decimal point of a unit
    /// (C# `GetUnitDefaultAccuracy`).
    #[inline]
    pub fn unit_default_accuracy(unit: U) -> u32 {
        unit.default_accuracy()
    }

    /// Finds a unit by its primary or alternative name (C# `ParseUnitName`).
    pub fn parse_unit_name(name: &str) -> Result<U, Error> {
        U::from_name(name).ok_or_else(|| Error::UnknownUnit(name.to_owned()))
    }
}

/// Compares two measurements (C# `CompareTo`, with Rust `f64` semantics for NaN and ∞).
///
/// Both values are converted to the base unit. Two finite values are equal when
/// `|v1 − v2| ≤ 1e-12 · max(|v1|, |v2|)` (the C# tolerance); everything else is compared as
/// `f64`: an infinity equals only the same infinity, and NaN is unordered (`None`), so it is
/// not equal even to itself. (C# orders NaN below everything and, through the tolerance, makes
/// an infinity equal to every number; neither is kept.)
fn compare<U: Unit>(a: Measurement<U>, b: Measurement<U>) -> Option<Ordering> {
    let v1 = a.value_in(U::BASE);
    let v2 = b.value_in(U::BASE);
    if v1.is_finite() && v2.is_finite() && (v1 - v2).abs() <= 1e-12 * v1.abs().max(v2.abs()) {
        return Some(Ordering::Equal);
    }
    v1.partial_cmp(&v2)
}

impl<U: Unit> PartialEq for Measurement<U> {
    /// Equal within the C# tolerance, see [`PartialOrd`](#impl-PartialOrd-for-Measurement<U>).
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        compare(*self, *other) == Some(Ordering::Equal)
    }
}

impl<U: Unit> PartialOrd for Measurement<U> {
    /// Compares in the base unit: two finite values within a relative `1e-12` of each other
    /// are equal (the C# tolerance); otherwise the values compare as `f64` — an infinity
    /// equals only the same infinity, and NaN is unordered.
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        compare(*self, *other)
    }
}

impl<U: Unit> From<(f64, U)> for Measurement<U> {
    #[inline]
    fn from((value, unit): (f64, U)) -> Self {
        Measurement::new(value, unit)
    }
}

impl<U: Unit> From<Measurement<U>> for (f64, U) {
    #[inline]
    fn from(m: Measurement<U>) -> Self {
        (m.value, m.unit)
    }
}

impl<U: Unit> Neg for Measurement<U> {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self {
        Measurement::new(-self.value, self.unit)
    }
}

impl<U: Unit> Add for Measurement<U> {
    type Output = Self;

    /// The sum in the unit of the left operand.
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Measurement::new(self.value + rhs.value_in(self.unit), self.unit)
    }
}

impl<U: Unit> Sub for Measurement<U> {
    type Output = Self;

    /// The difference in the unit of the left operand.
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Measurement::new(self.value - rhs.value_in(self.unit), self.unit)
    }
}

impl<U: Unit> Mul<f64> for Measurement<U> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: f64) -> Self {
        Measurement::new(self.value * rhs, self.unit)
    }
}

impl<U: Unit> Mul<Measurement<U>> for f64 {
    type Output = Measurement<U>;

    #[inline]
    fn mul(self, rhs: Measurement<U>) -> Measurement<U> {
        Measurement::new(rhs.value * self, rhs.unit)
    }
}

impl<U: Unit> Div<f64> for Measurement<U> {
    type Output = Self;

    #[inline]
    fn div(self, rhs: f64) -> Self {
        Measurement::new(self.value / rhs, self.unit)
    }
}

impl<U: Unit> Div for Measurement<U> {
    type Output = f64;

    /// The ratio of two measurements: the right one is converted into the unit of the left.
    #[inline]
    fn div(self, rhs: Self) -> f64 {
        self.value / rhs.value_in(self.unit)
    }
}

impl<U: Unit> AddAssign for Measurement<U> {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl<U: Unit> SubAssign for Measurement<U> {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl<U: Unit> MulAssign<f64> for Measurement<U> {
    #[inline]
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl<U: Unit> DivAssign<f64> for Measurement<U> {
    #[inline]
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::DistanceUnit;

    #[test]
    fn zeros_of_both_signs_are_equal() {
        let a = Measurement::new(0.0, DistanceUnit::Inch);
        let b = Measurement::new(-0.0, DistanceUnit::Meter);
        assert_eq!(compare(a, b), Some(Ordering::Equal));
    }
}
