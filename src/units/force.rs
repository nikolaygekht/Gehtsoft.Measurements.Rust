//! The units of force (C# `ForceUnit.cs`).

crate::define_units! {
    /// The units of force. Base unit: [`Newton`](ForceUnit::Newton).
    pub enum ForceUnit {
        /// Newton (aka kg·m/s²)
        Newton: "N" | "kg·m/s²", 3 => Base;
        /// Dyne.
        Dyne: "dyn", 3 => Divide(100000.0);
        /// Kilogram-force or kilopond.
        KilogramForce: "kp", 3 => Multiply(9.80665);
        /// Pound-force.
        PoundForce: "lbf", 3 => Multiply(4.448222);
        /// Poundal.
        Poundal: "pdl", 3 => Multiply(0.138255);
        /// Kilonewton.
        Kilonewton: "kN", 3 => Multiply(1000.0);
        /// Ounce-force (1/16 of a pound-force).
        OunceForce: "ozf", 3 => Multiply(4.448222 / 16.0);
    }
}
