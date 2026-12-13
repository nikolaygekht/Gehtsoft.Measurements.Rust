//! Reading and writing `f64` the way .NET does in the invariant culture.
//!
//! The text form must be readable by both libraries in both directions (PLAN0 "Text
//! compatibility with C#"), so the reader accepts the .NET grammar
//! `NumberStyles.Float | NumberStyles.AllowThousands` and the writers produce the strings .NET
//! produces for the formats the library uses (`"R"`/general, `"N<k>"`, `"F<k>"`). The decimal
//! digits themselves come from the Rust standard library, which, like .NET Core 3.0+, gives the
//! shortest round-trip digits and correctly rounded fixed-point digits.

use std::fmt::Write;

/// .NET `IsWhite`: space and `\t`, `\n`, `\v`, `\f`, `\r`.
fn is_white(c: u8) -> bool {
    c == b' ' || (0x09..=0x0D).contains(&c)
}

/// Parses a number like .NET `double.TryParse(text, NumberStyles.Float |
/// NumberStyles.AllowThousands, CultureInfo.InvariantCulture)`.
///
/// Accepted: leading and trailing white space, one leading sign (`+`/`-`, no space after it),
/// digits with `,` group separators in the integer part (only after the first digit), one `.`,
/// an optional exponent (`e`/`E`, optional sign, digits). Also the symbols `Infinity`,
/// `-Infinity`, `+Infinity`, `NaN`, `+NaN`, `-NaN` (case-insensitive).
pub(crate) fn parse(text: &str) -> Option<f64> {
    parse_with(text, true)
}

/// [`parse`] with or without `NumberStyles.AllowThousands` (`,` group separators).
pub(crate) fn parse_with(text: &str, allow_thousands: bool) -> Option<f64> {
    parse_digits(text, allow_thousands).or_else(|| parse_symbol(text))
}

fn parse_digits(text: &str, allow_thousands: bool) -> Option<f64> {
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() && is_white(b[i]) {
        i += 1;
    }

    // the text handed to `f64::from_str`: sign, digits, point, exponent, nothing else
    let mut number = String::with_capacity(b.len() + 1);
    if let Some(&sign @ (b'+' | b'-')) = b.get(i) {
        if sign == b'-' {
            number.push('-');
        }
        i += 1;
    }

    let mut digits = false;
    let mut decimal = false;
    loop {
        match b.get(i) {
            Some(&d @ b'0'..=b'9') => {
                digits = true;
                number.push(char::from(d));
            }
            Some(b'.') if !decimal => {
                decimal = true;
                number.push('.');
            }
            // a group separator is skipped, but only after a digit and before the point
            Some(b',') if allow_thousands && digits && !decimal => {}
            _ => break,
        }
        i += 1;
    }
    if !digits {
        return None;
    }

    // an exponent without digits is not an exponent: the `e` is left unread (and then
    // rejects the text as trailing garbage), as in .NET
    if let Some(b'e' | b'E') = b.get(i) {
        let mut j = i + 1;
        let mut exponent = String::from("e");
        if let Some(&sign @ (b'+' | b'-')) = b.get(j) {
            if sign == b'-' {
                exponent.push('-');
            }
            j += 1;
        }
        if let Some(b'0'..=b'9') = b.get(j) {
            while let Some(&d @ b'0'..=b'9') = b.get(j) {
                exponent.push(char::from(d));
                j += 1;
            }
            number.push_str(&exponent);
            i = j;
        }
    }

    while i < b.len() && is_white(b[i]) {
        i += 1;
    }
    // .NET also ignores trailing NUL characters
    if b[i..].iter().any(|&c| c != 0) {
        return None;
    }
    number.parse().ok()
}

fn parse_symbol(text: &str) -> Option<f64> {
    let text = text.trim();
    let is = |symbol: &str| text.eq_ignore_ascii_case(symbol);
    if is("Infinity") || is("+Infinity") {
        Some(f64::INFINITY)
    } else if is("-Infinity") {
        Some(f64::NEG_INFINITY)
    } else if is("NaN") || is("+NaN") || is("-NaN") {
        Some(f64::NAN)
    } else {
        None
    }
}

/// Writes the infinities and NaN as the .NET invariant symbols; `false` for a finite value.
fn write_symbol(out: &mut String, value: f64) -> bool {
    if value.is_nan() {
        out.push_str("NaN");
    } else if value == f64::INFINITY {
        out.push_str("Infinity");
    } else if value == f64::NEG_INFINITY {
        out.push_str("-Infinity");
    } else {
        return false;
    }
    true
}

/// Writes the shortest text that reads back as the same `f64`, laid out as .NET
/// `double.ToString()` lays it out (general format, shortest round-trip digits): fixed-point
/// unless the decimal exponent is below −4 or at least 17, then `d.dddE+XX` with at least two
/// exponent digits. Negative zero is `-0`. (The threshold is .NET 8's `max(digit count, 17)`,
/// checked against the real C# library: `1E-05`, `0.0001`, `10000000000000000`, `1E+17`.)
pub(crate) fn write_shortest(out: &mut String, value: f64) {
    if write_symbol(out, value) {
        return;
    }
    if value.is_sign_negative() {
        out.push('-');
    }
    if value == 0.0 {
        out.push('0');
        return;
    }

    // `{:e}` is the shortest round-trip form `d[.ddd]e<exp>`
    let scientific = format!("{:e}", value.abs());
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let count = i32::try_from(digits.len()).unwrap_or(i32::MAX);

    // .NET FormatGeneral: scale = exponent + 1, scientific when scale > max(count, 17) or
    // scale < -3
    if exponent >= count.max(17) || exponent < -4 {
        out.push_str(&digits[..1]);
        if digits.len() > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        let _ = write!(
            out,
            "E{}{:02}",
            if exponent < 0 { '-' } else { '+' },
            exponent.unsigned_abs()
        );
    } else if exponent < 0 {
        out.push_str("0.");
        for _ in 0..(-exponent - 1) {
            out.push('0');
        }
        out.push_str(&digits);
    } else {
        // the point goes after `exponent + 1` digits; pad with zeros if the digits run out
        let point = usize::try_from(exponent).unwrap_or(0) + 1;
        if digits.len() <= point {
            out.push_str(&digits);
            for _ in digits.len()..point {
                out.push('0');
            }
        } else {
            out.push_str(&digits[..point]);
            out.push('.');
            out.push_str(&digits[point..]);
        }
    }
}

/// Writes the value with exactly `decimals` digits after the point, as .NET `"N<k>"`
/// (`grouped`: `,` between groups of three integer digits) or `"F<k>"` (not grouped) does:
/// the exact binary value rounded half to even, a leading `-` for any negative value
/// (`-0.00` included).
pub(crate) fn write_fixed(out: &mut String, value: f64, decimals: usize, grouped: bool) {
    if write_symbol(out, value) {
        return;
    }
    // The exact decimal expansion of an f64 has at most 1074 digits after the point, so the
    // digits past that are zeros; `format!` panics on a precision above u16::MAX, so they are
    // appended here instead.
    const EXACT_DECIMALS: usize = 1074;
    let text = format!("{:.*}", decimals.min(EXACT_DECIMALS), value);
    let zeros = decimals.saturating_sub(EXACT_DECIMALS);
    let (sign, unsigned) = match text.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", text.as_str()),
    };
    out.push_str(sign);
    let (integer, fraction) = match unsigned.split_once('.') {
        Some((integer, fraction)) => (integer, Some(fraction)),
        None => (unsigned, None),
    };
    if grouped {
        for (i, digit) in integer.chars().enumerate() {
            if i > 0 && (integer.len() - i) % 3 == 0 {
                out.push(',');
            }
            out.push(digit);
        }
    } else {
        out.push_str(integer);
    }
    if let Some(fraction) = fraction {
        out.push('.');
        out.push_str(fraction);
    }
    out.extend(std::iter::repeat_n('0', zeros));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shortest(v: f64) -> String {
        let mut s = String::new();
        write_shortest(&mut s, v);
        s
    }

    fn fixed(v: f64, decimals: usize, grouped: bool) -> String {
        let mut s = String::new();
        write_fixed(&mut s, v, decimals, grouped);
        s
    }

    #[test]
    fn reads_the_dotnet_grammar() {
        let ok = [
            ("1", 1.0),
            ("1.", 1.0),
            (".5", 0.5),
            ("-.5", -0.5),
            ("+1.5", 1.5),
            ("1,234.5", 1234.5),
            ("1,,2", 12.0),
            ("1,", 1.0),
            ("1e3", 1000.0),
            ("1E+3", 1000.0),
            ("1.e-3", 0.001),
            (" \t1.5\r\n ", 1.5),
            ("1\0\0", 1.0),
            ("1e400", f64::INFINITY),
            ("1e-400", 0.0),
            ("1e99999999999999999999", f64::INFINITY),
            ("0e99999999999999999999", 0.0),
            ("-Infinity", f64::NEG_INFINITY),
            (" infinity ", f64::INFINITY),
            ("+Infinity", f64::INFINITY),
        ];
        for (text, expected) in ok {
            assert_eq!(parse(text), Some(expected), "{text:?}");
        }
        assert_eq!(parse_with("1,234.5", false), None);
        assert_eq!(parse_with("1234.5", false), Some(1234.5));
        assert!(parse("NaN").is_some_and(f64::is_nan));
        assert!(parse("-nan").is_some_and(f64::is_nan));
        assert!(parse("-0").is_some_and(|v| v == 0.0 && v.is_sign_negative()));

        let bad = [
            "", " ", ".", "-", "+-1", "--1", "- 1", ",1", "1.2.3", "1e", "1e+", "1 2", "1x",
            "0x10", "1_000", "inf", "nan1", "1\0 ",
        ];
        for text in bad {
            assert_eq!(parse(text).map(f64::to_bits), None, "{text:?}");
        }
    }

    #[test]
    fn writes_the_dotnet_general_format() {
        let cases = [
            (0.0, "0"),
            (-0.0, "-0"),
            (1.0, "1"),
            (-60.0, "-60"),
            (1.25, "1.25"),
            (0.1, "0.1"),
            (1.0 / 3.0, "0.3333333333333333"),
            (0.0001, "0.0001"),
            (0.00001, "1E-05"),
            (0.000012345, "1.2345E-05"),
            (100_000_000_000_000.0, "100000000000000"),
            (1e15, "1000000000000000"),
            (1e16, "10000000000000000"),
            (1.5e16, "15000000000000000"),
            (1e17, "1E+17"),
            (12345678901234568.0, "12345678901234568"),
            (1234567890123456.8, "1234567890123456.8"),
            (123456789012345680.0, "1.2345678901234568E+17"),
            (0.00012345678901234567, "0.00012345678901234567"),
            (f64::MAX, "1.7976931348623157E+308"),
            (5e-324, "5E-324"),
            (f64::NAN, "NaN"),
            (f64::NEG_INFINITY, "-Infinity"),
        ];
        for (value, expected) in cases {
            assert_eq!(shortest(value), expected, "{value:e}");
        }
    }

    #[test]
    fn writes_the_dotnet_number_and_fixed_formats() {
        assert_eq!(fixed(-1234.5678, 2, true), "-1,234.57");
        assert_eq!(fixed(1234567.0, 0, true), "1,234,567");
        assert_eq!(fixed(123.0, 3, true), "123.000");
        assert_eq!(fixed(-1234.5678, 3, false), "-1234.568");
        assert_eq!(fixed(-0.001, 2, true), "-0.00");
        assert_eq!(fixed(1.25, 1, true), "1.2"); // an exact tie rounds to even
        assert_eq!(fixed(f64::INFINITY, 2, true), "Infinity");
    }

    /// Rounding boundaries; the expected strings are the output of .NET 8
    /// `double.ToString("N<k>", CultureInfo.InvariantCulture)` (2026-12-13). `tools/csharp-compat`
    /// checks the same kind of values in bulk.
    #[test]
    fn rounds_at_the_boundaries_exactly_as_dotnet() {
        let cases = [
            // not exactly representable: the stored value decides (1.2345 is 1.23449999…)
            (1.2345, 3, "1.234"),
            (1.23456, 3, "1.235"),
            (1.2346, 3, "1.235"),
            (2.675, 2, "2.67"),
            // exact ties round to even
            (1.25, 1, "1.2"),
            (0.125, 2, "0.12"),
            (2.5, 0, "2"),
            (3.5, 0, "4"),
            (-2.5, 0, "-2"),
            (0.5, 0, "0"),
            (1.5, 0, "2"),
            (0.0625, 3, "0.062"),
            (0.375, 2, "0.38"),
            (1234.5, 0, "1,234"),
        ];
        for (value, decimals, expected) in cases {
            assert_eq!(
                fixed(value, decimals, true),
                expected,
                "{value} N{decimals}"
            );
        }
    }

    #[test]
    fn a_precision_beyond_the_std_formatter_limit_does_not_panic() {
        for decimals in [1074, 1075, 65_535, 65_536, 200_000] {
            let text = fixed(1.5, decimals, true);
            assert_eq!(text.len(), 2 + decimals, "{decimals}");
            assert!(text.starts_with("1.5") && text[3..].bytes().all(|b| b == b'0'));
        }
        let tiny = fixed(5e-324, 70_000, false);
        assert!(tiny.starts_with("0.000") && tiny.contains("494065645841246544"));
        assert_eq!(tiny.len(), 2 + 70_000);
    }
}
