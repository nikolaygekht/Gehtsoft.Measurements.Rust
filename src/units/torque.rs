//! Units of torque (moment of force) (C# `TorqueUnit.cs`).

crate::define_units! {
    /// Units of torque (moment of force). Base unit: [`NewtonMeter`](TorqueUnit::NewtonMeter).
    pub enum TorqueUnit {
        /// Newton-meter.
        NewtonMeter: "N·m" | "N-m", 3 => Base;
        /// Kilogram-force meter.
        KilogramForceMeter: "kgf·m" | "kgf-m", 3 => Multiply(9.80665);
        /// Foot-pound force.
        FootPoundForce: "ft·lbf" | "ft-lbf", 3 => Multiply(1.3558179483314);
        /// Inch-pound force.
        InchPoundForce: "in·lbf" | "in-lbf", 3 => Multiply(1.3558179483314 / 12.0);
        /// Kilonewton-meter.
        KilonewtonMeter: "kN·m" | "kN-m", 3 => Multiply(1000.0);
        /// Newton-centimeter.
        NewtonCentimeter: "N·cm" | "N-cm", 2 => Divide(100.0);
        /// Ounce-force inch.
        OunceForceInch: "ozf·in" | "ozf-in", 2 => Multiply(1.3558179483314 / 12.0 / 16.0);
    }
}
