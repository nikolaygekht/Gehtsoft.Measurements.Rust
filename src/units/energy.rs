//! Energy units (C# `EnergyUnit.cs`).

crate::define_units! {
    /// Energy units. Base unit: [`Joule`](EnergyUnit::Joule).
    pub enum EnergyUnit {
        /// Feet-pounds.
        FootPound: "ft·lb" | "ft-lb", 0 => Divide(0.737562149277);
        /// Joules.
        Joule: "J", 0 => Base;
        /// British Thermal Units.
        // named as in C#
        #[allow(clippy::upper_case_acronyms)]
        BTU: "BTU", 0 => Multiply(1055.05585262);
        /// Horsepower-hour.
        HpH: "hp·h" | "hp-h", 0 => Multiply(745.699872 * 3600.0);
        /// Watt-hour.
        Wh: "w·h" | "wh", 0 => Multiply(3600.0);
        /// Kilowatt-hour.
        // named as in C#
        #[allow(non_camel_case_types)]
        kWh: "kw·h" | "kwh", 0 => Multiply(3600000.0);
        /// Kilojoule.
        Kilojoule: "kJ", 0 => Multiply(1000.0);
        /// Thermochemical calorie.
        Calorie: "cal", 0 => Multiply(4.184);
        /// Thermochemical kilocalorie (food calorie)
        Kilocalorie: "kcal", 0 => Multiply(4184.0);
        /// Erg.
        Erg: "erg", 0 => Divide(10_000_000.0);
    }
}
