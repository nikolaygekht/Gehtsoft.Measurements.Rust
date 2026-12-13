//! Acceleration (C# `AccelerationUnit.cs`).

crate::define_units! {
    /// Acceleration. Base unit: [`Gal`](AccelerationUnit::Gal).
    pub enum AccelerationUnit {
        /// Gals or cm/s².
        Gal: "gal" | "cm/s²", 6 => Base;
        /// Feet per second in second.
        FeetPerSecondSquare: "ft/s²" | "ft/s2", 3 => Multiply(30.48);
        /// Meters per second in second.
        MeterPerSecondSquare: "m/s²" | "m/s2", 3 => Multiply(100.0);
        /// Earth gravity.
        EarthGravity: "g0", 3 => Multiply(980.665);
        /// Inches per second in second.
        InchesPerSecondSquare: "in/s²" | "in/s2", 3 => Multiply(2.54);
    }
}
