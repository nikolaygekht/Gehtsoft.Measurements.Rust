//! The unit kinds of the C# library.

mod angular;
mod distance;
mod temperature;

pub use angular::AngularUnit;
pub use distance::DistanceUnit;
pub use temperature::TemperatureUnit;

use crate::Measurement;

/// An angle.
pub type Angle = Measurement<AngularUnit>;
/// A distance.
pub type Distance = Measurement<DistanceUnit>;
/// A temperature.
pub type Temperature = Measurement<TemperatureUnit>;
