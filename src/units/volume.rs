//! Units of volume (C# `VolumeUnit.cs`).

crate::define_units! {
    /// Units of volume. Base unit: [`Milliliter`](VolumeUnit::Milliliter).
    pub enum VolumeUnit {
        /// Milliliter.
        Milliliter: "ml", 1 => Base;
        /// Liter.
        Liter: "l", 3 => Multiply(1000.0);
        /// Cubic Meter.
        CubicMeter: "m³" | "m3", 6 => Multiply(1_000_000.0);
        /// Cubic Inch.
        CubicInch: "in³" | "in3", 6 => Multiply(16.38706);
        /// Cubic Feet.
        CubicFeet: "ft³" | "ft3", 6 => Multiply(28316.83968);
        /// Cubic Yard.
        CubicYard: "yd³" | "yd3", 6 => Multiply(764554.9);
        /// Imperial pint.
        ImperialPint: "imp.pt", 1 => Multiply(568.26125);
        /// Imperial quart.
        ImperialQuart: "imp.qt", 1 => Multiply(1136.5225);
        /// Imperial gallon.
        ImperialGallon: "imp.gal", 1 => Multiply(4546.09);
        /// US fluid ounce.
        Ounce: "oz", 1 => Multiply(29.5735295625);
        /// US liquid pint.
        Pint: "pt", 1 => Multiply(473.176473);
        /// US liquid quart.
        Quart: "qt", 1 => Multiply(946.3529);
        /// US liquid gallon.
        Gallon: "gal", 1 => Multiply(3785.411784);
        /// Cubic centimeter (equal to one milliliter)
        CubicCentimeter: "cc", 1 => Multiply(1.0);
        /// Imperial fluid ounce.
        ImperialFluidOunce: "imp.oz", 1 => Multiply(28.4130625);
        /// Oil barrel (42 US gallons)
        OilBarrel: "bbl", 1 => Multiply(42.0 * 3785.411784);
        /// US teaspoon.
        Teaspoon: "tsp", 1 => Multiply(4.92892159375);
        /// US tablespoon.
        Tablespoon: "tbsp", 1 => Multiply(14.78676478125);
        /// US customary cup (8 US fluid ounces)
        Cup: "cup", 1 => Multiply(8.0 * 29.5735295625);
        /// Deciliter.
        Deciliter: "dl", 2 => Multiply(100.0);
        /// Centiliter.
        Centiliter: "cl", 1 => Multiply(10.0);
        /// Hectoliter.
        Hectoliter: "hl", 3 => Multiply(100_000.0);
        /// Cubic millimeter.
        CubicMillimeter: "mm³" | "mm3", 0 => Divide(1000.0);
    }
}
