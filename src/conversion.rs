//! Unit-to-base conversion rules.
//!
//! Port of C# `ConversionOperation`, `ConversionAttribute` and the expression builders of
//! `CodeGenerator.cs` (`ToBaseExpression`, `FromBaseExpression`, `OperationToExpression`,
//! `OperationToReverseExpression`). The arithmetic follows C#: the same operations in the same
//! order, division where C# divides and multiplication where it multiplies. Bit-exact agreement
//! with C# is not a requirement, but there is no reason to differ either.

/// One primitive step of the conversion from a unit to the base unit of its kind.
///
/// The variant names are those of the C# `ConversionOperation` enum. `None` is not needed: an
/// absent second step is `Option::None` in [`Conversion`].
#[derive(Clone, Copy, Debug)]
pub enum ConversionOp {
    /// The unit is the base unit. Must be the only step.
    Base,
    /// `value + factor` (reverse: `value - factor`).
    Add(f64),
    /// `value - factor` (reverse: `value + factor`).
    Subtract(f64),
    /// `factor - value` (reverse: `-(value - factor)`).
    SubtractFromFactor(f64),
    /// `value * factor` (reverse: `value / factor`).
    Multiply(f64),
    /// `value / factor` (reverse: `value * factor`).
    Divide(f64),
    /// `factor / value` (reverse: `factor / value`).
    DivideFactor(f64),
    /// `-value` (reverse: `-value`).
    Negate,
    /// `tan(value)` (reverse: `atan(value)`).
    Tan,
    /// `atan(value)` (reverse: `tan(value)`).
    Atan,
    /// A custom conversion: `(to_base, from_base)`. Must be the only step.
    ///
    /// Replaces C# `ICustomConversionOperation`, which was located by type name through
    /// reflection.
    Custom(fn(f64) -> f64, fn(f64) -> f64),
}

impl ConversionOp {
    /// Applies the step in the unit → base direction (C# `OperationToExpression`).
    #[inline]
    pub fn apply(self, value: f64) -> f64 {
        match self {
            ConversionOp::Base => value,
            ConversionOp::Add(factor) => value + factor,
            ConversionOp::Subtract(factor) => value - factor,
            ConversionOp::SubtractFromFactor(factor) => factor - value,
            ConversionOp::Multiply(factor) => value * factor,
            ConversionOp::Divide(factor) => value / factor,
            ConversionOp::DivideFactor(factor) => factor / value,
            ConversionOp::Negate => -value,
            ConversionOp::Tan => value.tan(),
            ConversionOp::Atan => value.atan(),
            ConversionOp::Custom(to_base, _) => to_base(value),
        }
    }

    /// Applies the step in the base → unit direction (C# `OperationToReverseExpression`).
    #[inline]
    pub fn apply_reverse(self, value: f64) -> f64 {
        match self {
            ConversionOp::Base => value,
            ConversionOp::Add(factor) => value - factor,
            ConversionOp::Subtract(factor) => value + factor,
            // literally `-(value - factor)`, not `factor - value`: the two differ in the sign
            // of a zero result
            ConversionOp::SubtractFromFactor(factor) => -(value - factor),
            ConversionOp::Multiply(factor) => value / factor,
            ConversionOp::Divide(factor) => value * factor,
            ConversionOp::DivideFactor(factor) => factor / value,
            ConversionOp::Negate => -value,
            ConversionOp::Tan => value.atan(),
            ConversionOp::Atan => value.tan(),
            ConversionOp::Custom(_, from_base) => from_base(value),
        }
    }
}

/// The conversion of a unit to the base unit: one or two [`ConversionOp`] steps
/// (C# `[Conversion(op1, f1, op2, f2)]`).
#[derive(Clone, Copy, Debug)]
pub struct Conversion {
    /// The first step.
    pub first: ConversionOp,
    /// The optional second step, applied after the first one.
    pub second: Option<ConversionOp>,
}

impl Conversion {
    /// Creates a conversion of one or two steps.
    pub const fn new(first: ConversionOp, second: Option<ConversionOp>) -> Self {
        Conversion { first, second }
    }

    /// Converts a value from the unit to the base unit: `second(first(value))`.
    #[inline]
    pub fn to_base(&self, value: f64) -> f64 {
        if let ConversionOp::Base = self.first {
            return value;
        }
        let value = self.first.apply(value);
        match self.second {
            Some(op) => op.apply(value),
            None => value,
        }
    }

    /// Converts a value from the base unit to the unit: the reverse steps in the reverse
    /// order, `reverse_first(reverse_second(value))`.
    #[inline]
    pub fn from_base(&self, value: f64) -> f64 {
        if let ConversionOp::Base = self.first {
            return value;
        }
        let value = match self.second {
            Some(op) => op.apply_reverse(value),
            None => value,
        };
        self.first.apply_reverse(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtract_from_factor_reverse_keeps_the_csharp_zero_sign() {
        // C# reverses `f - v` as `-(v - f)`; at v == f that is -0.0, while `f - v` is +0.0.
        let r = ConversionOp::SubtractFromFactor(2.0).apply_reverse(2.0);
        assert_eq!(r, 0.0);
        assert!(r.is_sign_negative());
    }

    #[test]
    fn two_steps_are_reversed_in_reverse_order() {
        // C# TestUnit.Unit7: Multiply 2, then Add 4
        let c = Conversion::new(ConversionOp::Multiply(2.0), Some(ConversionOp::Add(4.0)));
        assert_eq!(c.to_base(10.0), 24.0);
        assert_eq!(c.from_base(24.0), 10.0);
    }

    #[test]
    fn base_is_identity() {
        let c = Conversion::new(ConversionOp::Base, None);
        assert_eq!(c.to_base(1.5), 1.5);
        assert_eq!(c.from_base(1.5), 1.5);
    }
}
