//! Units of pressure (C# `PressureUnit.cs`).
//!
//! Not ported: the `[Obsolete]` C# member `TechincalAtmosphere` (use
//! `PressureUnit.TechnicalAtmosphere`).

crate::define_units! {
    /// Units of pressure. Base unit: [`Pascal`](PressureUnit::Pascal).
    pub enum PressureUnit {
        /// Pascal.
        Pascal: "pa" | "Pa", 0 => Base;
        /// Kilo Pascal.
        KiloPascal: "kPa", 1 => Multiply(1000.0);
        /// Bar.
        Bar: "bar", 3 => Multiply(100000.0);
        /// Millibar.
        Millibar: "mbar", 1 => Multiply(100.0);
        /// Atmosphere.
        Atmosphere: "atm", 3 => Multiply(101325.0);
        /// Millimeters of mercury.
        MillimetersOfMercury: "mmHg", 1 => Multiply(133.322387415);
        /// Inches of mercury.
        InchesOfMercury: "inHg", 2 => Multiply(3386.389);
        /// Pounds per square inch.
        PoundsPerSquareInch: "psi" | "lbf/in2", 1 => Multiply(6894.76);
        /// mm of water.
        MillimetersOfWater: "mmH2O", 2 => Multiply(9.80665);
        /// Technical atmosphere (one kilogram-force per square centimeter)
        TechnicalAtmosphere: "at", 3 => Multiply(98066.5);
        /// Hectopascal.
        Hectopascal: "hPa", 1 => Multiply(100.0);
        /// Megapascal.
        Megapascal: "MPa", 3 => Multiply(1_000_000.0);
        /// Torr (1/760 of a standard atmosphere)
        Torr: "torr", 2 => Multiply(101325.0 / 760.0);
        /// Inches of water (at standard gravity)
        InchesOfWater: "inH2O", 2 => Multiply(249.08890833);
        /// Pounds per square foot.
        PoundsPerSquareFoot: "psf" | "lbf/ft2", 2 => Multiply(6894.757293168 / 144.0);
        /// Kilopounds per square inch (thousand psi).
        KilopoundsPerSquareInch: "ksi", 3 => Multiply(6894.76 * 1000.0);
        /// Gigapascal.
        Gigapascal: "GPa", 3 => Multiply(1e9);
    }
}
