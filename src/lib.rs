//! Strongly-typed physical measurements that keep the unit they were created in.
//!
//! A Rust port of the C# library `Gehtsoft.Measurements` (1.1.19). A [`Measurement`] is a
//! value together with its unit; `100yd` stays yards until it is converted explicitly.
//! Conversions use the same floating-point operations and constants as the C# library.
//!
//! ```
//! use gehtsoft_measurements::{AngularUnit, DistanceUnit, Measurement};
//!
//! let range = DistanceUnit::Yard.new(100.0);
//! assert!((range.value_in(DistanceUnit::Meter) - 91.44).abs() < 1e-12);
//!
//! let click = Measurement::new(0.25, AngularUnit::MOA);
//! assert!(click * 4.0 == AngularUnit::MOA.new(1.0));
//! ```
//!
//! Unit kinds are enums declared with [`define_units!`], which consumers can use to declare
//! their own.
//!
//! With the cargo feature `serde` (on by default) a measurement serializes as its text form,
//! `"100yd"`, and a unit of this crate as its name, `"yd"` (module `serde_unit`).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod conversion;
pub mod dotnet;
mod error;
pub mod math;
mod measurement;
mod number;
mod oledate;
#[cfg(feature = "serde")]
mod serde_impl;
mod text;
pub mod typescript;
mod unit;
mod units;

pub use conversion::{Conversion, ConversionOp};
pub use error::Error;
pub use measurement::Measurement;
pub use oledate::OleDate;

// the examples of README.md run as doctests (`cargo test --doc`)
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
#[cfg(feature = "serde")]
pub use serde_impl::serde_unit;
pub use text::Format;
pub use unit::{Unit, UnitInfo};
pub use units::{
    Acceleration, AccelerationUnit, Angle, AngularUnit, Area, AreaDensity, AreaDensityUnit,
    AreaUnit, Density, DensityUnit, Distance, DistanceUnit, Energy, EnergyUnit, Force, ForceUnit,
    GasConsumption, GasConsumptionUnit, Momentum, MomentumUnit, Power, PowerUnit, Pressure,
    PressureUnit, RotationalSpeed, RotationalSpeedUnit, SolidAngle, SolidAngularUnit, Temperature,
    TemperatureUnit, Time, TimeUnit, Torque, TorqueUnit, Velocity, VelocityUnit, Volume,
    VolumeUnit, Weight, WeightUnit,
};

#[doc(hidden)]
pub use unit::private as __private;
