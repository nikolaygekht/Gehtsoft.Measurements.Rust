//! Distance units (C# `DistanceUnit.cs`).

crate::define_units! {
    /// Distance units. Base unit: [`Inch`](DistanceUnit::Inch).
    pub enum DistanceUnit {
        /// English line (1/12 inch).
        Line: "ln" | "'''", 1 => Divide(12.0);
        /// Russian line (1/10 inch).
        RussianLine: "rln", 1 => Divide(10.0);
        /// Inch.
        Inch: "in" | "\"", 1 => Base;
        /// Foot.
        Foot: "ft" | "'", 2 => Multiply(12.0);
        /// Yard.
        Yard: "yd", 2 => Multiply(36.0);
        /// Mile.
        Mile: "mi", 3 => Multiply(63360.0);
        /// Nautical mile.
        NauticalMile: "nm", 3 => Multiply(1_852_000.0), Divide(25.4);
        /// Millimeter.
        Millimeter: "mm", 0 => Divide(25.4);
        /// Centimeter.
        Centimeter: "cm", 1 => Divide(2.54);
        /// Meter.
        Meter: "m", 1 => Divide(25.4), Multiply(1000.0);
        /// Kilometer.
        Kilometer: "km", 3 => Divide(25.4), Multiply(1_000_000.0);
        /// Typographical/DTP point (1/72 inch).
        Point: "pt", 1 => Divide(72.0);
        /// Typographical/DTP pica (1/6 inch).
        Pica: "p", 1 => Divide(6.0);
        /// Micrometer (micron).
        Micrometer: "µm", 0 => Divide(25400.0);
        /// Decimeter.
        Decimeter: "dm", 2 => Divide(0.254);
        /// Thou (1/1000 inch).
        Thou: "thou", 0 => Divide(1000.0);
        /// Furlong (660 international feet).
        ///
        /// Based on the international foot (0.3048 m), consistent with `Foot`/`Mile`; some
        /// references use the US survey foot for the furlong (~0.30480061 m).
        Furlong: "fur", 3 => Multiply(7920.0);
        /// Fathom (6 international feet).
        Fathom: "ftm", 2 => Multiply(72.0);
        /// Hand (4 inches).
        Hand: "hh", 1 => Multiply(4.0);
    }
}
