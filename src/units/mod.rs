//! The unit kinds of the C# library, one file per C# unit enum.
//!
//! The tables were generated from the C# sources and are checked against them with
//! `tools/compare-unit-tables.js`.

mod acceleration;
mod angular;
mod area;
mod area_density;
mod density;
mod distance;
mod energy;
mod force;
mod gas_consumption;
mod momentum;
mod power;
mod pressure;
mod rotational_speed;
mod solid_angular;
mod temperature;
mod time;
mod torque;
mod velocity;
mod volume;
mod weight;

pub use acceleration::AccelerationUnit;
pub use angular::AngularUnit;
pub use area::AreaUnit;
pub use area_density::AreaDensityUnit;
pub use density::DensityUnit;
pub use distance::DistanceUnit;
pub use energy::EnergyUnit;
pub use force::ForceUnit;
pub use gas_consumption::GasConsumptionUnit;
pub use momentum::MomentumUnit;
pub use power::PowerUnit;
pub use pressure::PressureUnit;
pub use rotational_speed::RotationalSpeedUnit;
pub use solid_angular::SolidAngularUnit;
pub use temperature::TemperatureUnit;
pub use time::TimeUnit;
pub use torque::TorqueUnit;
pub use velocity::VelocityUnit;
pub use volume::VolumeUnit;
pub use weight::WeightUnit;

use crate::Measurement;

/// An acceleration.
pub type Acceleration = Measurement<AccelerationUnit>;
/// An angle.
pub type Angle = Measurement<AngularUnit>;
/// An area.
pub type Area = Measurement<AreaUnit>;
/// An area density (mass per area; also the sectional density of a bullet).
pub type AreaDensity = Measurement<AreaDensityUnit>;
/// A density.
pub type Density = Measurement<DensityUnit>;
/// A distance.
pub type Distance = Measurement<DistanceUnit>;
/// An energy.
pub type Energy = Measurement<EnergyUnit>;
/// A force.
pub type Force = Measurement<ForceUnit>;
/// A fuel consumption.
pub type GasConsumption = Measurement<GasConsumptionUnit>;
/// A momentum or an impulse.
pub type Momentum = Measurement<MomentumUnit>;
/// A power.
pub type Power = Measurement<PowerUnit>;
/// A pressure.
pub type Pressure = Measurement<PressureUnit>;
/// A rotational (angular) speed.
pub type RotationalSpeed = Measurement<RotationalSpeedUnit>;
/// A solid angle.
pub type SolidAngle = Measurement<SolidAngularUnit>;
/// A temperature.
pub type Temperature = Measurement<TemperatureUnit>;
/// A duration.
pub type Time = Measurement<TimeUnit>;
/// A torque.
pub type Torque = Measurement<TorqueUnit>;
/// A velocity.
pub type Velocity = Measurement<VelocityUnit>;
/// A volume.
pub type Volume = Measurement<VolumeUnit>;
/// A weight (mass).
pub type Weight = Measurement<WeightUnit>;
