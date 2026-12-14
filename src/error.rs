//! The crate error type.

/// Errors reported by the library.
///
/// The library never panics on bad input: everything that can fail on data coming from outside
/// (a unit name, a text form of a measurement) returns `Result<_, Error>`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The name does not belong to any unit of the requested kind
    /// (C# `Measurement<T>.ParseUnitName` throws `ArgumentException("Unknown unit")`).
    #[error("unknown unit name `{0}`")]
    UnknownUnit(String),

    /// The text is not a measurement of the requested kind: no known unit name ends it, or
    /// the part in front of the name is not a number (C# `Parse` throws `FormatException`).
    #[error("`{0}` is not a valid measurement")]
    InvalidMeasurement(String),

    /// The format string is not one of the supported .NET numeric formats: `"NF"`, `""`, `"ND"`,
    /// `"N<k>"`, `"F<k>"`, `"E<k>"`, `"G<k>"`, `"R"` (custom patterns such as `"0.00"` and the
    /// `C`/`P`/`D`/`X` formats are not supported).
    #[error("unsupported measurement format `{0}`")]
    InvalidFormat(String),

    /// An argument is out of its range: a range whose lowest value is above its highest one
    /// (`clamp`), a number of decimals .NET does not round to (`round`, more than 15), a date
    /// outside the supported range (C# `ArgumentException` / `ArgumentOutOfRangeException`).
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
}
