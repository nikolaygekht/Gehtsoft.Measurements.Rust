//! `f64` text in the .NET invariant-culture forms, for code that exchanges plain numbers (not
//! measurements) with C# — e.g. the ballistic calculator's `"0.325G7"` coefficients and `.drg`
//! files.
//!
//! The same reader and writers the measurement text form uses; their .NET compatibility is
//! checked by `tools/csharp-compat`.
//!
//! ```
//! use gehtsoft_measurements::dotnet;
//!
//! assert_eq!(dotnet::parse_float("1,234.5", true), Some(1234.5));
//! assert_eq!(dotnet::parse_float("1,234.5", false), None);
//! assert_eq!(dotnet::to_string(1e17), "1E+17");
//! assert_eq!(dotnet::to_fixed(1234.5678, 2, true), "1,234.57");
//! assert_eq!(dotnet::to_exponential(1234.5678, 3, false), "1.235E+003");
//! assert_eq!(dotnet::to_general(1234.5678, 3, false), "1.23E+03");
//! ```

use crate::number;

/// .NET `double.TryParse(text, NumberStyles.Float [| NumberStyles.AllowThousands],
/// CultureInfo.InvariantCulture)`: `None` where .NET returns `false`.
pub fn parse_float(text: &str, allow_thousands: bool) -> Option<f64> {
    number::parse_with(text, allow_thousands)
}

/// .NET `value.ToString(CultureInfo.InvariantCulture)` (the general format, shortest round-trip
/// digits): `"0.325"`, `"1E+17"`, `"-0"`, `"NaN"`.
pub fn to_string(value: f64) -> String {
    let mut out = String::new();
    number::write_shortest(&mut out, value);
    out
}

/// .NET `value.ToString("N<decimals>")` (`grouped`, with `,` between thousands) or
/// `"F<decimals>"` (not grouped) in the invariant culture.
pub fn to_fixed(value: f64, decimals: usize, grouped: bool) -> String {
    let mut out = String::new();
    number::write_fixed(&mut out, value, decimals, grouped);
    out
}

/// .NET `value.ToString("E<decimals>")` (`lower_case`: `"e<decimals>"`) in the invariant
/// culture: `"1.235E+003"`, `"-0.000000e+000"`. The digits are the exact binary value rounded
/// half to even.
pub fn to_exponential(value: f64, decimals: usize, lower_case: bool) -> String {
    let mut out = String::new();
    number::write_exponential(&mut out, value, decimals, lower_case);
    out
}

/// .NET `value.ToString("G<digits>")` (`lower_case`: `"g<digits>"`) in the invariant culture:
/// `"1.23E+03"`, `"0.333"`. `digits == 0` is `"G"`/`"R"`, the shortest round-trip text (then
/// with `lower_case == false` the same as [`to_string`]).
pub fn to_general(value: f64, digits: usize, lower_case: bool) -> String {
    let mut out = String::new();
    number::write_general(&mut out, value, digits, lower_case);
    out
}
