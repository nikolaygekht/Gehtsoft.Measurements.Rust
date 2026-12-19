//! The [`Unit`] trait and the [`define_units!`](crate::define_units) macro.

use std::fmt::Debug;
use std::hash::Hash;

use crate::conversion::Conversion;
use crate::measurement::Measurement;

/// The description of one unit: the data of the C# `[Unit]` and `[Conversion]` attributes.
#[derive(Clone, Copy, Debug)]
pub struct UnitInfo<U: 'static> {
    /// The unit.
    pub unit: U,
    /// The primary name, used for formatting and parsing (`"in"`).
    pub name: &'static str,
    /// The alternative names, accepted by parsing only (`"\""` for inches; C#
    /// `UnitAttribute.AlternativeNames`).
    pub alternative_names: &'static [&'static str],
    /// The default number of digits after the decimal point (format `"ND"`).
    pub default_accuracy: u32,
    /// The conversion to the base unit of the kind.
    pub conversion: Conversion,
}

impl<U> UnitInfo<U> {
    /// The primary name followed by the alternative names: every name parsing accepts.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + use<U> {
        std::iter::once(self.name).chain(self.alternative_names.iter().copied())
    }
}

/// A unit of one kind of measurement (distance, angle, …).
///
/// Implemented by the enums that [`define_units!`](crate::define_units) generates; use the macro
/// rather than implementing the trait by hand. Replaces the C# convention of an `enum` with
/// `[Unit]`/`[Conversion]` attributes, read through reflection.
pub trait Unit: Copy + Eq + Hash + Debug + 'static {
    /// The base unit of the kind: every conversion goes through it.
    const BASE: Self;

    /// All units of the kind, in declaration order.
    fn units() -> &'static [UnitInfo<Self>];

    /// The description of this unit.
    fn info(self) -> &'static UnitInfo<Self>;

    /// The primary name (C# `Measurement<T>.GetUnitName`).
    #[inline]
    fn name(self) -> &'static str {
        self.info().name
    }

    /// The first alternative name, if the unit has one (C# `UnitAttribute.AlternativeName`).
    #[inline]
    fn alternative_name(self) -> Option<&'static str> {
        self.info().alternative_names.first().copied()
    }

    /// All alternative names, accepted by parsing only (C# `UnitAttribute.AlternativeNames`).
    #[inline]
    fn alternative_names(self) -> &'static [&'static str] {
        self.info().alternative_names
    }

    /// The default number of digits after the decimal point
    /// (C# `Measurement<T>.GetUnitDefaultAccuracy`).
    #[inline]
    fn default_accuracy(self) -> u32 {
        self.info().default_accuracy
    }

    /// The conversion of the unit to the base unit.
    #[inline]
    fn conversion(self) -> Conversion {
        self.info().conversion
    }

    /// Converts a value in this unit to the base unit (C# `Measurement<T>.ToBase`).
    #[inline]
    fn to_base(self, value: f64) -> f64 {
        self.info().conversion.to_base(value)
    }

    /// Converts a value in the base unit to this unit (C# `Measurement<T>.FromBase`).
    // the C# name, the pair of `to_base`; reads as `unit.from_base(value)`
    #[allow(clippy::wrong_self_convention)]
    #[inline]
    fn from_base(self, value: f64) -> f64 {
        self.info().conversion.from_base(value)
    }

    /// Finds the unit by its primary or alternative name; the comparison is exact (ordinal).
    fn from_name(name: &str) -> Option<Self> {
        Self::units()
            .iter()
            .find(|info| info.names().any(|n| n == name))
            .map(|info| info.unit)
    }

    /// Creates a measurement of `value` in this unit (C# `unit.New(value)`).
    // `DistanceUnit::Yard.new(100.0)` is the agreed sugar (PLAN0 "Decisions")
    #[allow(clippy::wrong_self_convention)]
    #[inline]
    fn new(self, value: f64) -> Measurement<Self> {
        Measurement::new(value, self)
    }
}

/// Declares an enum of units and implements [`Unit`](crate::Unit) for it.
///
/// This is the extension point for consumer-defined units (in C#, any `enum` with `[Unit]` and
/// `[Conversion]` attributes). One line per unit:
///
/// ```text
/// Variant: "name" [| "alternative name" ...], default_accuracy => first_step [, second_step];
/// ```
///
/// A step is a [`ConversionOp`](crate::ConversionOp) variant —
/// `Base`, `Add(f)`, `Subtract(f)`, `SubtractFromFactor(f)`, `Multiply(f)`, `Divide(f)`,
/// `DivideFactor(f)`, `Negate`, `Tan`, `Atan` or `Custom(to_base_fn, from_base_fn)` — describing
/// the conversion **from the unit to the base unit**; the reverse conversion is derived. Factors
/// are `f64` expressions (`12.0`, `4.54609 / 1.609344`). A unit may have any number of
/// alternative names (`Watt: "w" | "W", 1 => Base;`); all of them parse, the primary name
/// formats.
///
/// ```
/// use gehtsoft_measurements::{define_units, Measurement, Unit};
///
/// define_units! {
///     /// Lengths of a ruler.
///     pub enum RulerUnit {
///         /// Inch (the base unit).
///         Inch: "in" | "\"", 1 => Base;
///         /// Centimeter.
///         Centimeter: "cm", 1 => Divide(2.54);
///         /// Meter.
///         Meter: "m", 2 => Divide(25.4), Multiply(1000.0);
///     }
/// }
///
/// let m = RulerUnit::Meter.new(1.0);
/// assert!((m.value_in(RulerUnit::Inch) - 39.37007874015748).abs() < 1e-12);
/// assert_eq!(RulerUnit::BASE, RulerUnit::Inch);
/// assert_eq!(RulerUnit::from_name("\""), Some(RulerUnit::Inch));
/// ```
///
/// The rules C# checks at run time (`UnitUtils.GetBase`, `UnitUtils.AddParseName`) are
/// **compile errors** here: exactly one unit must be the base,
///
/// ```compile_fail
/// gehtsoft_measurements::define_units! {
///     enum NoBase { A: "a", 0 => Multiply(2.0); }
/// }
/// ```
///
/// ```compile_fail
/// gehtsoft_measurements::define_units! {
///     enum TwoBases { A: "a", 0 => Base; B: "b", 0 => Base; }
/// }
/// ```
///
/// names must be unique across primary and alternative names,
///
/// ```compile_fail
/// gehtsoft_measurements::define_units! {
///     enum SameName { A: "a", 0 => Base; B: "b" | "a", 0 => Multiply(2.0); }
/// }
/// ```
///
/// and `Base` and `Custom` must be the only step.
///
/// ```compile_fail
/// gehtsoft_measurements::define_units! {
///     enum BaseWithSecondStep { A: "a", 0 => Base, Multiply(2.0); }
/// }
/// ```
#[macro_export]
macro_rules! define_units {
    (
        $(#[$enum_meta:meta])*
        $vis:vis enum $Enum:ident {
            $(
                $(#[$meta:meta])*
                $Variant:ident : $name:literal $(| $alt:literal)* , $accuracy:literal
                    => $op1:ident $(( $($arg1:expr),+ ))?
                    $(, $op2:ident $(( $($arg2:expr),+ ))? )? ;
            )+
        }
    ) => {
        $(#[$enum_meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        $vis enum $Enum {
            $(
                $(#[$meta])*
                $Variant,
            )+
        }

        impl $Enum {
            #[doc(hidden)]
            pub const __UNITS: &'static [$crate::UnitInfo<$Enum>] = &[
                $(
                    $crate::UnitInfo {
                        unit: $Enum::$Variant,
                        name: $name,
                        alternative_names: &[$($alt),*],
                        default_accuracy: $accuracy,
                        conversion: $crate::Conversion::new(
                            $crate::ConversionOp::$op1 $(( $($arg1),+ ))?,
                            $crate::__unit_option!(
                                $( $crate::ConversionOp::$op2 $(( $($arg2),+ ))? )?
                            ),
                        ),
                    },
                )+
            ];

            /// Creates a measurement of `value` in this unit.
            #[allow(clippy::wrong_self_convention)]
            #[inline]
            pub const fn new(self, value: f64) -> $crate::Measurement<Self> {
                $crate::Measurement::new(value, self)
            }
        }

        const _: () = $crate::__private::validate_units(<$Enum>::__UNITS);

        impl $crate::Unit for $Enum {
            const BASE: Self = $crate::__private::base_unit(<$Enum>::__UNITS);

            #[inline]
            fn units() -> &'static [$crate::UnitInfo<Self>] {
                Self::__UNITS
            }

            #[inline]
            fn info(self) -> &'static $crate::UnitInfo<Self> {
                // the variants carry no explicit discriminants, so they are 0, 1, … in the
                // declaration order, which is the order of the table
                &Self::__UNITS[self as usize]
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __unit_option {
    () => {
        ::core::option::Option::None
    };
    ($value:expr) => {
        ::core::option::Option::Some($value)
    };
}

/// Compile-time checks used by [`define_units!`](crate::define_units). Not a public API.
#[doc(hidden)]
pub mod private {
    use crate::conversion::ConversionOp;
    use crate::unit::UnitInfo;

    /// Checks a unit table; any violation fails the build.
    pub const fn validate_units<U>(units: &[UnitInfo<U>]) {
        let mut base_count = 0;
        let mut i = 0;
        while i < units.len() {
            let conversion = &units[i].conversion;
            if matches!(conversion.first, ConversionOp::Base) {
                base_count += 1;
            }
            if matches!(
                conversion.first,
                ConversionOp::Base | ConversionOp::Custom(..)
            ) && conversion.second.is_some()
            {
                panic!("define_units!: `Base` and `Custom` must be the only conversion step");
            }
            if matches!(
                conversion.second,
                Some(ConversionOp::Base | ConversionOp::Custom(..))
            ) {
                panic!("define_units!: `Base` and `Custom` cannot be the second conversion step");
            }
            if units[i].name.is_empty() {
                panic!("define_units!: a unit name must not be empty");
            }
            let mut k = 0;
            while k < units[i].alternative_names.len() {
                let alternative = units[i].alternative_names[k];
                if alternative.is_empty() {
                    panic!("define_units!: a unit name must not be empty");
                }
                if name_is_taken(units, i, alternative, k + 1) {
                    panic!("define_units!: the same unit name is used more than once");
                }
                k += 1;
            }
            if name_is_taken(units, i, units[i].name, 0) {
                panic!("define_units!: the same unit name is used more than once");
            }
            i += 1;
        }
        if base_count != 1 {
            panic!("define_units!: exactly one unit must be declared as `Base`");
        }
    }

    /// Whether `name` of unit `index` is already used by an earlier unit, or, for the
    /// alternative name number `alternatives` (`0` for the primary name, `k + 1` for the
    /// alternative `k`), by the primary name or an earlier alternative of the same unit.
    const fn name_is_taken<U>(
        units: &[UnitInfo<U>],
        index: usize,
        name: &str,
        alternative: usize,
    ) -> bool {
        let mut j = 0;
        while j < index {
            if str_eq(units[j].name, name) {
                return true;
            }
            let mut k = 0;
            while k < units[j].alternative_names.len() {
                if str_eq(units[j].alternative_names[k], name) {
                    return true;
                }
                k += 1;
            }
            j += 1;
        }
        if alternative == 0 {
            return false;
        }
        if str_eq(units[index].name, name) {
            return true;
        }
        let mut k = 0;
        while k + 1 < alternative {
            if str_eq(units[index].alternative_names[k], name) {
                return true;
            }
            k += 1;
        }
        false
    }

    const fn str_eq(a: &str, b: &str) -> bool {
        let (a, b) = (a.as_bytes(), b.as_bytes());
        if a.len() != b.len() {
            return false;
        }
        let mut i = 0;
        while i < a.len() {
            if a[i] != b[i] {
                return false;
            }
            i += 1;
        }
        true
    }

    /// The unit declared as `Base`.
    pub const fn base_unit<U: Copy>(units: &[UnitInfo<U>]) -> U {
        let mut i = 0;
        while i < units.len() {
            if matches!(units[i].conversion.first, ConversionOp::Base) {
                return units[i].unit;
            }
            i += 1;
        }
        panic!("define_units!: exactly one unit must be declared as `Base`");
    }
}
