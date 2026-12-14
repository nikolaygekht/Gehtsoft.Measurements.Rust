//! The text form of a measurement: `"<value><unit name>"`, e.g. `"100yd"`, `"-1.5E-05rad"`.
//!
//! Port of C# `Measurement<T>.TryParseInternal` and `ToString(format)` /`TryFormat`
//! (`Measurement.cs`), invariant culture only.

use std::fmt::{self, Alignment, Display, Write};
use std::str::FromStr;

use crate::error::Error;
use crate::measurement::Measurement;
use crate::number;
use crate::unit::Unit;

/// A format of the text form: the .NET standard numeric format applied to the value, followed by
/// the unit name (C# `Measurement.ToString(format)`, invariant culture).
///
/// [`Full`](Format::Full) is what files are written with: it reads back as exactly the same
/// value; the others round it (`General` with 17 or more digits still reads back exactly).
/// [`Measurement::parse`] reads the output of every format, and the output is the same text C#
/// writes for the same format string (checked by `tools/csharp-compat` for `NF`, `ND`,
/// `N0`–`N3`, `F3`, `E0`, `E3`, `E6`, `e3`, `G`, `G3`, `g3`, `G7`, `G15`, `G17`, `R`), so C#
/// reads it as well.
///
/// The digits are those of .NET Core 3.0+/.NET 8: the exact binary value rounded half to even
/// (`1.25` with one decimal is `1.2`, `2.675` is stored as `2.67499999…` and gives `2.67`).
/// .NET custom numeric formats (`"0.00"`, `"#,##0"`) and the other standard ones (`C`, `P`,
/// `D`, `X`) are not supported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Format {
    /// `"NF"` (or `""`): all the digits needed to read the value back exactly; exponent
    /// notation for very large and very small magnitudes (`1E+17`, `1E-05`).
    Full,
    /// `"ND"`: [`Number`](Format::Number) with the default accuracy of the unit.
    DefaultAccuracy,
    /// `"N<k>"`: `k` digits after the point, `,` between groups of thousands (`1,234.50`).
    Number(usize),
    /// `"F<k>"`: `k` digits after the point, no group separators (`1234.50`).
    Fixed(usize),
    /// `"E<k>"`/`"e<k>"`: exponent notation with `decimals` digits after the point (6 when the
    /// format string has no number), the exponent with a sign and at least three digits:
    /// `1.234560E+003`, `1.235e+003` (`lower_case`), `-0.000E+000`.
    Exponential {
        /// Digits after the point.
        decimals: usize,
        /// `e` instead of `E` (the format string `"e<k>"`).
        lower_case: bool,
    },
    /// `"G<k>"`/`"g<k>"`: `digits` significant digits, trailing zeros dropped; fixed-point
    /// unless the decimal exponent (after rounding) is below −4 or at least `digits`, then
    /// exponent notation with at least two exponent digits (`1.23E+03`, `1E-05`, `0.0001`).
    ///
    /// `digits == 0` (`"G"`, `"G0"`, `"R"`, `"R<k>"` — .NET ignores the precision of `R`) is
    /// the shortest text that reads back exactly, the same as [`Full`](Format::Full) when
    /// `lower_case` is `false`.
    General {
        /// Significant digits; 0 for the shortest round-trip digits.
        digits: usize,
        /// `e` instead of `E` in the exponent (the format strings `"g<k>"`, `"r"`).
        lower_case: bool,
    },
}

/// The largest precision .NET accepts in a standard numeric format string.
const MAX_PRECISION: usize = 999_999_999;

impl FromStr for Format {
    type Err = Error;

    /// Parses `"NF"`, `""`, `"ND"`, and the .NET standard numeric formats `"N<k>"`, `"F<k>"`,
    /// `"E<k>"`, `"G<k>"`, `"R"` (the letter in either case; without the number `N`/`F` mean
    /// two digits, `E` six, `G` the shortest round-trip digits, as in .NET; `k` up to
    /// 999 999 999). Anything else, custom formats such as `"0.00"` included, is
    /// [`Error::InvalidFormat`].
    fn from_str(text: &str) -> Result<Self, Error> {
        let invalid = || Error::InvalidFormat(text.to_owned());
        match text {
            "" | "NF" => return Ok(Format::Full),
            "ND" => return Ok(Format::DefaultAccuracy),
            _ => {}
        }
        let mut chars = text.chars();
        let kind = chars.next().ok_or_else(invalid)?;
        let digits = chars.as_str();
        let precision = if digits.is_empty() {
            None
        } else if digits.bytes().all(|b| b.is_ascii_digit()) {
            Some(
                digits
                    .parse::<usize>()
                    .ok()
                    .filter(|p| *p <= MAX_PRECISION)
                    .ok_or_else(invalid)?,
            )
        } else {
            return Err(invalid());
        };
        let lower_case = kind.is_ascii_lowercase();
        match kind {
            'N' | 'n' => Ok(Format::Number(precision.unwrap_or(2))),
            'F' | 'f' => Ok(Format::Fixed(precision.unwrap_or(2))),
            'E' | 'e' => Ok(Format::Exponential {
                decimals: precision.unwrap_or(6),
                lower_case,
            }),
            'G' | 'g' => Ok(Format::General {
                digits: precision.unwrap_or(0),
                lower_case,
            }),
            'R' | 'r' => Ok(Format::General {
                digits: 0,
                lower_case,
            }),
            _ => Err(invalid()),
        }
    }
}

impl<U: Unit> Measurement<U> {
    /// Parses the text form, e.g. `"100yd"`, `"1e3m"`, `"-1,234.5\""` (C# `Parse` with the
    /// invariant culture).
    ///
    /// The unit name must end the text; the longest name that does wins, and if what is in
    /// front of it is not a number, the next shorter one is tried (so `"1.5mrad"` is
    /// milliradians and `"2in/100yd"` is inches per 100 yards). The number follows the .NET
    /// invariant grammar: optional white space around it, one leading sign, `,` group
    /// separators, `.`, exponent.
    pub fn parse(text: &str) -> Result<Self, Error> {
        parse_measurement(text)
            .map(|(value, unit)| Measurement::new(value, unit))
            .ok_or_else(|| Error::InvalidMeasurement(text.to_owned()))
    }

    /// The text form in the given format.
    ///
    /// ```
    /// use gehtsoft_measurements::{DistanceUnit, Format};
    ///
    /// let m = DistanceUnit::Meter.new(1234.5678);
    /// assert_eq!(m.to_string(), "1234.5678m");
    /// assert_eq!(m.format(Format::DefaultAccuracy), "1,234.6m");
    /// assert_eq!(m.format(Format::Number(2)), "1,234.57m");
    /// assert_eq!(m.format("F3".parse().unwrap()), "1234.568m");
    /// assert_eq!(m.format("E3".parse().unwrap()), "1.235E+003m");
    /// assert_eq!(m.format("G3".parse().unwrap()), "1.23E+03m");
    /// ```
    pub fn format(self, format: Format) -> String {
        let mut out = String::new();
        self.write_text(&mut out, format);
        out
    }

    fn write_text(self, out: &mut String, format: Format) {
        match format {
            Format::Full => number::write_shortest(out, self.value()),
            Format::DefaultAccuracy => {
                let accuracy = usize::try_from(self.unit().default_accuracy()).unwrap_or(0);
                number::write_fixed(out, self.value(), accuracy, true);
            }
            Format::Number(decimals) => number::write_fixed(out, self.value(), decimals, true),
            Format::Fixed(decimals) => number::write_fixed(out, self.value(), decimals, false),
            Format::Exponential {
                decimals,
                lower_case,
            } => number::write_exponential(out, self.value(), decimals, lower_case),
            Format::General { digits, lower_case } => {
                number::write_general(out, self.value(), digits, lower_case);
            }
        }
        out.push_str(self.unit().name());
    }
}

/// C# `TryParseInternal`: the longest unit name that ends the text, retried with shorter
/// names while the remainder is not a number.
fn parse_measurement<U: Unit>(text: &str) -> Option<(f64, U)> {
    // at least one character must be left for the value in front of the name; byte lengths
    // order the candidates the same way as the C# UTF-16 lengths, because every candidate is
    // a suffix of the same text
    let mut max_length = text.len();
    loop {
        let mut found: Option<(usize, U)> = None;
        for info in U::units() {
            for name in std::iter::once(info.name).chain(info.alternative_name) {
                if name.len() >= max_length || found.is_some_and(|(length, _)| name.len() <= length)
                {
                    continue;
                }
                if text.ends_with(name) {
                    found = Some((name.len(), info.unit));
                }
            }
        }
        let (length, unit) = found?;
        if let Some(value) = number::parse(&text[..text.len() - length]) {
            return Some((value, unit));
        }
        max_length = length;
    }
}

impl<U: Unit> FromStr for Measurement<U> {
    type Err = Error;

    /// Same as [`Measurement::parse`].
    fn from_str(text: &str) -> Result<Self, Error> {
        Measurement::parse(text)
    }
}

impl<U: Unit> Display for Measurement<U> {
    /// `{}` is [`Format::Full`] (C# `ToString()`/`Text`), `{:.k}` is [`Format::Number`]`(k)`
    /// (C# `{m:Nk}`). Width, fill and alignment are honoured.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let format = match f.precision() {
            Some(decimals) => Format::Number(decimals),
            None => Format::Full,
        };
        let mut text = String::new();
        self.write_text(&mut text, format);
        write_padded(f, &text)
    }
}

/// `Formatter::pad` would treat the precision as a maximum width, so the padding is done here.
pub(crate) fn write_padded(f: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
    let length = text.chars().count();
    let padding = f.width().map_or(0, |width| width.saturating_sub(length));
    if padding == 0 {
        return f.write_str(text);
    }
    let (before, after) = match f.align() {
        Some(Alignment::Right) => (padding, 0),
        Some(Alignment::Center) => (padding / 2, padding - padding / 2),
        Some(Alignment::Left) | None => (0, padding),
    };
    let fill = f.fill();
    for _ in 0..before {
        f.write_char(fill)?;
    }
    f.write_str(text)?;
    for _ in 0..after {
        f.write_char(fill)?;
    }
    Ok(())
}
