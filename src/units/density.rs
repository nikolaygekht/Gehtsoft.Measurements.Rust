//! Units of density (C# `DensityUnit.cs`).
//!
//! Not ported: the `[Obsolete]` C# member `OuncesPerCubicFeet` (use
//! `DensityUnit.OuncesPerCubicInch`).

crate::define_units! {
    /// Units of density. Base unit:
    /// [`KilogramPerCubicMeter`](DensityUnit::KilogramPerCubicMeter).
    pub enum DensityUnit {
        /// Grams per cubic centimeter.
        GramPerCubicCentimeter: "g/cm³" | "g/cm3", 0 => Multiply(1000.0);
        /// Kilograms per cubic meter.
        KilogramPerCubicMeter: "kg/m³" | "kg/m3", 3 => Base;
        /// Pounds per cubic inch.
        PoundsPerCubicInch: "lb/in³" | "lb/in3", 0 => Multiply(27679.9);
        /// Pounds per cubic foot.
        PoundsPerCubicFoot: "lb/ft³" | "lb/ft3", 2 => Multiply(16.0185);
        /// Grains per cubic inch (powder loading density)
        GrainsPerCubicInch: "gr/in³" | "gr/in3", 3 => Multiply(64.79891 / 16.387064);
        /// Kilograms per liter.
        KilogramPerLiter: "kg/l", 3 => Multiply(1000.0);
        /// Pounds per US gallon.
        PoundsPerGallon: "lb/gal", 2 => Multiply(453.59237 / 3.785411784);
        /// Ounces per cubic inch.
        OuncesPerCubicInch: "oz/in³" | "oz/in3", 0 => Multiply(1729.994);
        /// Grams per liter (equal to kilograms per cubic meter).
        GramPerLiter: "g/l", 3 => Multiply(1.0);
    }
}
