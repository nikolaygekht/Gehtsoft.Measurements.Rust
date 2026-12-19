//! Units of rotational (angular) speed (C# `RotationalSpeedUnit.cs`).

// the C# approximations of π and 2π are kept, so values agree with C#
#![allow(clippy::approx_constant)]

crate::define_units! {
    /// Units of rotational (angular) speed. Base unit:
    /// [`RadianPerSecond`](RotationalSpeedUnit::RadianPerSecond).
    pub enum RotationalSpeedUnit {
        /// Radians per second.
        RadianPerSecond: "rad/s", 3 => Base;
        /// Revolutions per minute.
        RevolutionsPerMinute: "rpm", 1 => Multiply(6.28318530717958 / 60.0);
        /// Hertz (revolutions per second)
        Hertz: "Hz", 3 => Multiply(6.28318530717958);
        /// Revolutions per second.
        RevolutionsPerSecond: "rps", 3 => Multiply(6.28318530717958);
        /// Degrees per second.
        DegreePerSecond: "°/s" | "deg/s", 2 => Multiply(3.14159265358979 / 180.0);
    }
}
