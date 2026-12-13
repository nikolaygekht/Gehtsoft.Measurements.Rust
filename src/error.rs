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
}
