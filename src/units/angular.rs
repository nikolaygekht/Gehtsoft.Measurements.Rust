//! Angular units (C# `AngularUnit.cs`).
//!
//! π is the C# literal `3.14159265358979` (and 2π `6.28318530717958`), **not**
//! `std::f64::consts::PI`, so the converted values agree with those of the C# library.

// the C# approximations of π and 2π are deliberate, see above
#![allow(clippy::approx_constant)]

crate::define_units! {
    /// Angular units. Base unit: [`Radian`](AngularUnit::Radian).
    pub enum AngularUnit {
        /// Radian (2π radians per full circle).
        Radian: "rad", 6 => Base;
        /// Degree (360 degrees per full circle).
        Degree: "°" | "deg", 4 => Divide(180.0), Multiply(3.14159265358979);
        /// Minute of angle (1/60 of a degree).
        // named as in C#, the name the ballistic code is ported with
        #[allow(clippy::upper_case_acronyms)]
        MOA: "moa" | "arcmin", 2 => Divide(10800.0), Multiply(3.14159265358979);
        /// Military mil (1/6400 of a circle).
        Mil: "mil", 2 => Divide(3200.0), Multiply(3.14159265358979);
        /// Milliradian (1/1000 of a radian).
        MRad: "mrad", 2 => Divide(1000.0);
        /// Thousand (Soviet/Russian or Finnish military unit): π/3000 rad, 1/6000 of a circle.
        Thousand: "ths", 2 => Divide(3000.0), Multiply(3.14159265358979);
        /// Inches per 100 yards.
        InchesPer100Yards: "in/100yd", 2 => Divide(3600.0), Atan;
        /// Centimeters per 100 meters.
        CmPer100Meters: "cm/100m", 2 => Divide(10000.0), Atan;
        /// Incline in percent.
        Percent: "%" | "percent", 0 => Divide(100.0), Atan;
        /// Turn (one full circle).
        Turn: "turn", 0 => Multiply(6.28318530717958);
        /// Gradian (1/400 of a full circle).
        Gradian: "gon" | "ᵍ", 0 => Multiply(6.28318530717958), Divide(400.0);
        /// Second of angle (1/60 of a minute of angle, 1/3600 of a degree).
        ArcSecond: "arcsec", 1 => Divide(648000.0), Multiply(3.14159265358979);
        /// Swedish streck (1/6300 of a circle).
        Streck: "streck", 2 => Divide(3150.0), Multiply(3.14159265358979);
    }
}
