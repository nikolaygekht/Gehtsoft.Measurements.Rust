//! Solid angle units (C# `SolidAngularUnit.cs`).

// the C# constants are copied verbatim, digits beyond f64 precision included
#![allow(clippy::excessive_precision)]

crate::define_units! {
    /// Solid angle units. Base unit: [`Steradian`](SolidAngularUnit::Steradian).
    pub enum SolidAngularUnit {
        /// Steradian/square radian (4π per full sphere)
        Steradian: "sr", 6 => Base;
        /// Square degree.
        SquareDegree: "deg2" | "sqdeg", 6 => Multiply(3.0461741978670859934674354937889e-4);
        /// Square minute of angle.
        SquareMinute: "moa2" | "sqmoa", 6 => Multiply(8.4615949940752388707428763716359e-8);
    }
}
