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

/// A format of the text form (C# format strings `"NF"`, `"ND"`, `"N<k>"`, `"F<k>"`).
///
/// [`Full`](Format::Full) is what files are written with: it reads back as exactly the same
/// value. The other .NET numeric formats (`E<k>`, `G<k>`, …) are planned, not yet supported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Format {
    /// `"NF"` (or `""`): all the digits needed to read the value back exactly; exponent
    /// notation for very large and very small magnitudes (`1E+15`, `1E-05`).
    Full,
    /// `"ND"`: [`Number`](Format::Number) with the default accuracy of the unit.
    DefaultAccuracy,
    /// `"N<k>"`: `k` digits after the point, `,` between groups of thousands (`1,234.50`).
    Number(usize),
    /// `"F<k>"`: `k` digits after the point, no group separators (`1234.50`).
    Fixed(usize),
}

/// The largest precision .NET accepts in a standard numeric format string.
const MAX_PRECISION: usize = 999_999_999;

impl FromStr for Format {
    type Err = Error;

    /// Parses `"NF"`, `""`, `"ND"`, `"N"`/`"N<k>"` and `"F"`/`"F<k>"` (the letters `N`/`F` of
    /// the numeric formats also in lower case; `N`/`F` alone mean two digits, as in .NET).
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
            2
        } else if digits.bytes().all(|b| b.is_ascii_digit()) {
            digits
                .parse::<usize>()
                .ok()
                .filter(|p| *p <= MAX_PRECISION)
                .ok_or_else(invalid)?
        } else {
            return Err(invalid());
        };
        match kind {
            'N' | 'n' => Ok(Format::Number(precision)),
            'F' | 'f' => Ok(Format::Fixed(precision)),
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
fn write_padded(f: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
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
