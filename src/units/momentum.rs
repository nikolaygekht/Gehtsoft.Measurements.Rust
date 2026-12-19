//! Units of momentum and impulse (C# `MomentumUnit.cs`).

crate::define_units! {
    /// Units of momentum and impulse. Base unit: [`NewtonSecond`](MomentumUnit::NewtonSecond).
    ///
    /// Momentum (mass times velocity) and impulse (force times time) are the same quantity, so
    /// one enumeration serves both: a newton-second equals a kilogram-meter per second.
    pub enum MomentumUnit {
        /// Newton-second (equal to kilogram-meter per second).
        NewtonSecond: "N·s" | "N-s" | "kg·m/s" | "kg-m/s", 3 => Base;
        /// Dyne-second (equal to gram-centimeter per second).
        DyneSecond: "dyn·s" | "dyn-s" | "g·cm/s" | "g-cm/s", 1 => Divide(100_000.0);
        /// Kilogram-force second.
        KilogramForceSecond: "kgf·s" | "kgf-s", 3 => Multiply(9.80665);
        /// Pound-force second.
        PoundForceSecond: "lbf·s" | "lbf-s", 3 => Multiply(4.448222);
        /// Pound-foot per second.
        PoundFootPerSecond: "lb·ft/s" | "lb-ft/s", 3 => Multiply(0.45359237 * 0.3048);
    }
}
