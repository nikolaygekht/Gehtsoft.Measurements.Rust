//! Units of gas consumption (C# `GasConsumptionUnit.cs`).

crate::define_units! {
    /// Units of gas consumption. Base unit: [`LiterPerKm`](GasConsumptionUnit::LiterPerKm).
    pub enum GasConsumptionUnit {
        /// Liters per km.
        LiterPerKm: "l/km", 5 => Base;
        /// Liters per 100km.
        LiterPer100Km: "l/100km", 1 => Divide(100.0);
        /// Miles per gallon.
        MilesPerGallon: "mpg" | "mi/gal", 1 => DivideFactor(2.35214583);
        /// Kilometers per liter.
        KilometersPerLiter: "km/l", 1 => DivideFactor(1.0);
        /// Imperial (UK) miles per gallon.
        ImperialMilesPerGallon: "imp.mpg" | "imp.mi/gal", 1 => DivideFactor(4.54609 / 1.609344);
    }
}
