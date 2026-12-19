//! Weight units (C# `WeightUnit.cs`).
//!
//! Not ported: the `[Obsolete]` C# member `Neuton` (use `WeightUnit.Newton`).

crate::define_units! {
    /// Weight units. Base unit: [`Grain`](WeightUnit::Grain).
    pub enum WeightUnit {
        /// Grains.
        Grain: "gr", 0 => Base;
        /// Ounces.
        Ounce: "oz", 1 => Multiply(437.5);
        /// Grams.
        Gram: "g", 1 => Multiply(15.4323583529);
        /// Pounds.
        Pound: "lb", 3 => Multiply(7000.0);
        /// Kilograms.
        Kilogram: "kg", 3 => Multiply(15432.3583529);
        /// Dram.
        Dram: "dr", 1 => Multiply(1.7718451953125);
        /// Troy Ounce.
        TroyOz: "tr.oz", 1 => Multiply(15.4323583529 * 31.1034768);
        /// Metric Tonne.
        Tonne: "t", 3 => Multiply(15432358.3529);
        /// US Tonne (2000 pounds)
        USTonne: "us.t", 3 => Multiply(14_000_000.0);
        /// UK Tonne (2240 pounds)
        UKTonne: "uk.t", 3 => Multiply(15_680_000.0);
        /// Newton (weight expressed as its mass-equivalent at standard gravity)
        Newton: "N", 3 => Multiply(1573.6626);
        /// Milligram.
        Milligram: "mg", 0 => Multiply(15.4323583529 / 1000.0);
        /// Stone (14 pounds)
        Stone: "st", 2 => Multiply(14.0 * 7000.0);
        /// Metric carat (0.2 gram)
        Carat: "ct", 2 => Multiply(0.2 * 15.4323583529);
        /// Slug (mass accelerated one foot per second squared by one pound-force)
        Slug: "slug", 3 => Multiply(14.5939029372 * 15432.3583529);
        /// Microgram.
        Microgram: "µg" | "ug" | "mcg", 0 => Multiply(15.4323583529 / 1_000_000.0);
        /// Troy pound (12 troy ounces, 5760 grains).
        TroyPound: "tr.lb", 3 => Multiply(5760.0);
        /// Pennyweight (1/20 of a troy ounce, 24 grains).
        Pennyweight: "dwt", 2 => Multiply(24.0);
        /// US (short) hundredweight, 100 pounds.
        USHundredweight: "us.cwt", 3 => Multiply(100.0 * 7000.0);
        /// UK (long) hundredweight, 112 pounds.
        UKHundredweight: "uk.cwt", 3 => Multiply(112.0 * 7000.0);
    }
}
