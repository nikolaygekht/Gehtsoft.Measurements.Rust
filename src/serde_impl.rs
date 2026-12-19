//! serde support (cargo feature `serde`, on by default).
//!
//! - A [`Measurement`] is its full-precision text, `"100yd"` (the C# `MeasurementJsonConverter`
//!   form, `Format::Full`, which reads back as exactly the same value and unit). Reading also
//!   accepts the default C# `System.Text.Json` shape, an object with one `value` property
//!   (`{"value":"100yd"}`); other properties of that object are ignored.
//! - The unit enums of this crate are their primary names (`"yd"`); reading accepts the
//!   alternative names too (`"\""` for inches). Enums declared by a consumer with
//!   [`define_units!`](crate::define_units) can use the same form through [`serde_unit`].

use std::fmt;
use std::marker::PhantomData;

use serde::de::{self, Deserializer, IgnoredAny, MapAccess, Visitor};
use serde::{Deserialize, Serialize, Serializer};

use crate::error::Error;
use crate::measurement::Measurement;
use crate::unit::Unit;
use crate::units::{
    AccelerationUnit, AngularUnit, AreaDensityUnit, AreaUnit, DensityUnit, DistanceUnit,
    EnergyUnit, ForceUnit, GasConsumptionUnit, MomentumUnit, PowerUnit, PressureUnit,
    RotationalSpeedUnit, SolidAngularUnit, TemperatureUnit, TimeUnit, TorqueUnit, VelocityUnit,
    VolumeUnit, WeightUnit,
};

impl<U: Unit> Serialize for Measurement<U> {
    /// The text form in [`Format::Full`](crate::Format::Full), e.g. `"100yd"`.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de, U: Unit> Deserialize<'de> for Measurement<U> {
    /// A string parsed by [`Measurement::parse`], or (in self-describing formats such as JSON)
    /// an object `{"value":"<text>"}`. Anything else is an error.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let visitor = MeasurementVisitor(PhantomData);
        if deserializer.is_human_readable() {
            deserializer.deserialize_any(visitor)
        } else {
            // binary formats cannot tell a string from an object without a hint
            deserializer.deserialize_str(visitor)
        }
    }
}

struct MeasurementVisitor<U>(PhantomData<U>);

impl<'de, U: Unit> Visitor<'de> for MeasurementVisitor<U> {
    type Value = Measurement<U>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a measurement as a string such as \"100yd\"")
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Self::Value, E> {
        Measurement::parse(text).map_err(E::custom)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut value: Option<Measurement<U>> = None;
        while let Some(key) = map.next_key::<String>()? {
            if key == "value" {
                if value.is_some() {
                    return Err(de::Error::duplicate_field("value"));
                }
                let text = map.next_value::<String>()?;
                value = Some(Measurement::parse(&text).map_err(de::Error::custom)?);
            } else {
                map.next_value::<IgnoredAny>()?;
            }
        }
        value.ok_or_else(|| de::Error::missing_field("value"))
    }
}

/// `#[serde(with = "gehtsoft_measurements::serde_unit")]` for a unit enum declared with
/// [`define_units!`](crate::define_units): the unit is written as its primary name and read by
/// its primary or alternative name (the unit enums of this crate implement `Serialize` and
/// `Deserialize` that way already).
///
/// ```
/// use gehtsoft_measurements::define_units;
///
/// define_units! {
///     /// Lengths of a ruler.
///     pub enum RulerUnit {
///         /// Inch.
///         Inch: "in" | "\"", 1 => Base;
///         /// Centimeter.
///         Centimeter: "cm", 1 => Divide(2.54);
///     }
/// }
///
/// #[derive(serde::Serialize, serde::Deserialize)]
/// struct Settings {
///     #[serde(with = "gehtsoft_measurements::serde_unit")]
///     unit: RulerUnit,
/// }
///
/// let json = serde_json::to_string(&Settings { unit: RulerUnit::Centimeter }).unwrap();
/// assert_eq!(json, r#"{"unit":"cm"}"#);
/// let settings: Settings = serde_json::from_str(r#"{"unit":"\""}"#).unwrap();
/// assert_eq!(settings.unit, RulerUnit::Inch);
/// ```
pub mod serde_unit {
    use super::*;

    /// Writes the primary name of the unit.
    pub fn serialize<U: Unit, S: Serializer>(unit: &U, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(unit.name())
    }

    /// Reads a unit by its primary or alternative name (exact comparison).
    pub fn deserialize<'de, U: Unit, D: Deserializer<'de>>(deserializer: D) -> Result<U, D::Error> {
        deserializer.deserialize_str(UnitVisitor(PhantomData))
    }
}

struct UnitVisitor<U>(PhantomData<U>);

impl<'de, U: Unit> Visitor<'de> for UnitVisitor<U> {
    type Value = U;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a unit name such as \"yd\"")
    }

    fn visit_str<E: de::Error>(self, name: &str) -> Result<U, E> {
        U::from_name(name).ok_or_else(|| E::custom(Error::UnknownUnit(name.to_owned())))
    }
}

/// `Serialize`/`Deserialize` of the unit enums of this crate through [`serde_unit`].
macro_rules! unit_serde {
    ($($Unit:ty),+ $(,)?) => {
        $(
            impl Serialize for $Unit {
                /// The primary name of the unit.
                fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                    serde_unit::serialize(self, serializer)
                }
            }

            impl<'de> Deserialize<'de> for $Unit {
                /// The unit by its primary or alternative name.
                fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    serde_unit::deserialize(deserializer)
                }
            }
        )+
    };
}

unit_serde!(
    AccelerationUnit,
    AngularUnit,
    AreaUnit,
    AreaDensityUnit,
    DensityUnit,
    DistanceUnit,
    EnergyUnit,
    ForceUnit,
    GasConsumptionUnit,
    MomentumUnit,
    PowerUnit,
    PressureUnit,
    RotationalSpeedUnit,
    SolidAngularUnit,
    TemperatureUnit,
    TimeUnit,
    TorqueUnit,
    VelocityUnit,
    VolumeUnit,
    WeightUnit,
);
