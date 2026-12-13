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

    /// The format string is not one of `"NF"`, `""`, `"ND"`, `"N<k>"`, `"F<k>"`.
    #[error("unsupported measurement format `{0}`")]
    InvalidFormat(String),
}
