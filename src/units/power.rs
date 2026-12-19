//! Units of power (C# `PowerUnit.cs`).
//!
//! Not ported: the `[Obsolete]` C# members `MetricHoursePower` (use
//! `PowerUnit.MetricHorsePower`), `MechanicalHoursePower` (use
//! `PowerUnit.MechanicalHorsePower`).

crate::define_units! {
    /// Units of power. Base unit: [`Watt`](PowerUnit::Watt).
    pub enum PowerUnit {
        /// Watt.
        Watt: "w" | "W", 1 => Base;
        /// Foot-pound force.
        FootPound: "ft⋅lbf" | "ft-lbf", 1 => Multiply(1.3558179483314);
        /// Metric horse power.
        MetricHorsePower: "ps", 1 => Multiply(735.49875);
        /// Imperial/Mechanical horse power.
        MechanicalHorsePower: "hp", 1 => Multiply(745.699872);
        /// Kilowatt.
        Kilowatt: "kw" | "kW", 1 => Multiply(1000.0);
        /// Megawatt.
        Megawatt: "Mw" | "MW", 3 => Multiply(1_000_000.0);
        /// British Thermal Units per hour.
        BTUPerHour: "BTU/h", 1 => Multiply(0.29307107);
    }
}
