//! Temperature units (C# `TemperatureUnit.cs`).

crate::define_units! {
    /// Temperature units. Base unit: [`Fahrenheit`](TemperatureUnit::Fahrenheit).
    pub enum TemperatureUnit {
        /// Degrees Fahrenheit.
        Fahrenheit: "°F" | "F", 1 => Base;
        /// Degrees Celsius.
        Celsius: "°C" | "C", 1 => Multiply(1.8), Add(32.0);
        /// Kelvin.
        Kelvin: "°K" | "K", 1 => Multiply(1.8), Subtract(459.67);
        /// Rankine scale (C# spells it `Rankin`).
        Rankin: "°R" | "R", 1 => Subtract(459.67);
        /// Réaumur scale.
        Reaumur: "°Re" | "Re", 1 => Multiply(2.25), Add(32.0);
        /// Delisle scale.
        Delisle: "°De" | "De", 1 => Multiply(-1.2), Add(212.0);
    }
}
