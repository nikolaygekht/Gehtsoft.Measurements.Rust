//! Temperature units (C# `TemperatureUnit.cs`).
//!
//! Not ported: the `[Obsolete]` C# member `Rankin` (use `TemperatureUnit.Rankine`); the
//! associated constant [`TemperatureUnit::Rankin`] keeps the name of 0.1.0 compiling.

crate::define_units! {
    /// Temperature units. Base unit: [`Fahrenheit`](TemperatureUnit::Fahrenheit).
    pub enum TemperatureUnit {
        /// Degrees Fahrenheit.
        Fahrenheit: "°F" | "F", 1 => Base;
        /// Degrees Celsius.
        Celsius: "°C" | "C", 1 => Multiply(1.8), Add(32.0);
        /// Kelvin.
        Kelvin: "°K" | "K", 1 => Multiply(1.8), Subtract(459.67);
        /// Réaumur scale.
        Reaumur: "°Re" | "Re", 1 => Multiply(2.25), Add(32.0);
        /// Delisle scale.
        Delisle: "°De" | "De", 1 => Multiply(-1.2), Add(212.0);
        /// Rankine scale.
        Rankine: "°R" | "R", 1 => Subtract(459.67);
    }
}

impl TemperatureUnit {
    /// The misspelled name of [`Rankine`](TemperatureUnit::Rankine), kept for compatibility
    /// (C# `[Obsolete] TemperatureUnit.Rankin`).
    #[deprecated(since = "0.1.1", note = "use `TemperatureUnit::Rankine`")]
    #[allow(non_upper_case_globals)]
    pub const Rankin: Self = Self::Rankine;
}
