//! Units of area (C# `AreaUnit.cs`).

crate::define_units! {
    /// Units of area. Base unit: [`SquareMillimeter`](AreaUnit::SquareMillimeter).
    pub enum AreaUnit {
        /// Square millimeter.
        SquareMillimeter: "mm²" | "mm2", 0 => Base;
        /// Square centimeter.
        SquareCentimeter: "cm²" | "cm2", 0 => Multiply(100.0);
        /// Square meter.
        SquareMeter: "m²" | "m2", 0 => Multiply(1000000.0);
        /// Square kilometer.
        SquareKilometer: "km²" | "km2", 0 => Multiply(1e12);
        /// Square inch.
        SquareInch: "in²" | "in2", 0 => Multiply(645.16);
        /// Square foot.
        SquareFoot: "ft²" | "ft2", 0 => Multiply(92903.04);
        /// Square yard.
        SquareYard: "yd²" | "yd2", 0 => Multiply(836127.36);
        /// Square mile.
        SquareMile: "mi²" | "mi2", 0 => Multiply(2589988110000.0);
        /// Acre.
        Acre: "ac", 0 => Multiply(4046856422.4);
        /// Hectare.
        Hectare: "ha", 0 => Multiply(1e+10);
        /// Ar (1/100 of hectare, "sotka")
        Ar: "ar", 0 => Multiply(1e+8);
    }
}
