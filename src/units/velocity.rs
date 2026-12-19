//! The units of velocity (C# `VelocityUnit.cs`).

crate::define_units! {
    /// The units of velocity. Base unit: [`MetersPerSecond`](VelocityUnit::MetersPerSecond).
    pub enum VelocityUnit {
        /// Meters per second.
        MetersPerSecond: "m/s" | "mps", 0 => Base;
        /// Kilometers per hour.
        KilometersPerHour: "km/h" | "kmph", 1 => Divide(3.6);
        /// Feet per second.
        FeetPerSecond: "ft/s" | "fps", 1 => Multiply(0.3048);
        /// Miles per hour.
        MilesPerHour: "mi/h" | "mph", 1 => Multiply(0.44704);
        /// Knots.
        Knot: "kt", 1 => Multiply(1852.0 / 3600.0);
        /// Inches per second.
        InchesPerSecond: "in/s", 1 => Multiply(0.0254);
        /// Centimeters per second.
        CentimetersPerSecond: "cm/s", 1 => Multiply(0.01);
        /// Feet per minute.
        FeetPerMinute: "ft/min", 1 => Multiply(0.3048 / 60.0);
        /// Kilometers per second.
        KilometersPerSecond: "km/s", 3 => Multiply(1000.0);
        /// Meters per minute.
        MetersPerMinute: "m/min", 1 => Divide(60.0);
        /// Millimeters per second.
        MillimetersPerSecond: "mm/s", 1 => Divide(1000.0);
    }
}
