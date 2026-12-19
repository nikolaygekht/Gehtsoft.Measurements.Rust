//! Units of area density (C# `AreaDensityUnit.cs`).

crate::define_units! {
    /// Units of area density (mass per unit of area). Base unit:
    /// [`KilogramPerSquareMeter`](AreaDensityUnit::KilogramPerSquareMeter).
    ///
    /// Covers the grammage of paper and fabric (g/m²) as well as the sectional density of a
    /// bullet, which is its weight divided by the square of its diameter, customarily in pounds
    /// per square inch.
    pub enum AreaDensityUnit {
        /// Kilogram per square meter.
        KilogramPerSquareMeter: "kg/m²" | "kg/m2", 3 => Base;
        /// Gram per square meter (grammage of paper and fabric).
        GramPerSquareMeter: "g/m²" | "g/m2" | "gsm", 1 => Divide(1000.0);
        /// Gram per square centimeter.
        GramPerSquareCentimeter: "g/cm²" | "g/cm2", 3 => Multiply(10.0);
        /// Gram per square millimeter.
        GramPerSquareMillimeter: "g/mm²" | "g/mm2", 3 => Multiply(1000.0);
        /// Pound per square inch (the customary unit of bullet sectional density).
        PoundPerSquareInch: "lb/in²" | "lb/in2", 3 => Multiply(0.45359237 / 0.00064516);
        /// Pound per square foot.
        PoundPerSquareFoot: "lb/ft²" | "lb/ft2", 3 => Multiply(0.45359237 / 0.09290304);
        /// Ounce per square yard (fabric weight).
        OuncePerSquareYard: "oz/yd²" | "oz/yd2", 2 => Multiply(0.028349523125 / 0.83612736);
    }
}
