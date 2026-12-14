//! Reading and writing `f64` the way .NET does in the invariant culture.
//!
//! The text form must be readable by both libraries in both directions (PLAN0 "Text
//! compatibility with C#"), so the reader accepts the .NET grammar
//! `NumberStyles.Float | NumberStyles.AllowThousands` and the writers produce the strings .NET
//! produces for the standard numeric formats the library supports (`"G"`/`"G<k>"`/`"R"`,
//! `"E<k>"`, `"N<k>"`, `"F<k>"`). The decimal digits themselves come from the Rust standard
//! library, which, like .NET Core 3.0+, gives the shortest round-trip digits and correctly
//! rounded digits for a given precision (the exact binary value, ties to even).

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

/// More significant digits than any `f64` has in its exact decimal expansion (at most 767), so
/// asking the std formatter for this many gives every non-zero digit; the rest are zeros.
/// (`format!` panics on a precision above `u16::MAX`, so larger precisions are capped to this.)
const EXACT_SIGNIFICANT_DIGITS: usize = 800;

/// Splits the std scientific form `d[.ddd]e<exp>` of a non-negative finite value into its
/// digits (no point) and the decimal exponent.
fn split_scientific(scientific: &str) -> (String, i32) {
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((scientific, "0"));
    let digits = mantissa.chars().filter(|c| *c != '.').collect();
    (digits, exponent.parse().unwrap_or(0))
}

/// Writes the shortest text that reads back as the same `f64`, laid out as .NET
/// `double.ToString()` lays it out (general format, shortest round-trip digits): fixed-point
/// unless the decimal exponent is below −4 or at least 17, then `d.dddE+XX` with at least two
/// exponent digits. Negative zero is `-0`. (The threshold is .NET 8's `max(digit count, 17)`,
/// checked against the real C# library: `1E-05`, `0.0001`, `10000000000000000`, `1E+17`.)
pub(crate) fn write_shortest(out: &mut String, value: f64) {
    write_general(out, value, 0, false);
}

/// Writes the value as .NET `"G<digits>"` (`lower_case`: `"g<digits>"`, exponent letter `e`):
/// `digits` significant digits (the exact binary value rounded half to even), trailing zeros
/// dropped, fixed-point unless the decimal exponent after rounding is below −4 or at least
/// `digits`, then `d.dddE+XX` (at least two exponent digits). `digits == 0` is `"G"`/`"R"`: the
/// shortest round-trip digits, with the threshold `max(digit count, 17)` instead of `digits`.
pub(crate) fn write_general(out: &mut String, value: f64, digits: usize, lower_case: bool) {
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

    let (mut significant, exponent, threshold) = if digits == 0 {
        // `{:e}` is the shortest round-trip form `d[.ddd]e<exp>`
        let (significant, exponent) = split_scientific(&format!("{:e}", value.abs()));
        let count = i32::try_from(significant.len()).unwrap_or(i32::MAX);
        (significant, exponent, count.max(17))
    } else {
        // `{:.*e}` rounds the exact value half to even, as .NET does since Core 3.0
        let decimals = digits.min(EXACT_SIGNIFICANT_DIGITS) - 1;
        let (significant, exponent) = split_scientific(&format!("{:.*e}", decimals, value.abs()));
        (
            significant,
            exponent,
            i32::try_from(digits).unwrap_or(i32::MAX),
        )
    };
    let kept = significant.trim_end_matches('0').len().max(1);
    significant.truncate(kept);
    write_general_layout(out, &significant, exponent, threshold, lower_case);
}

/// .NET `FormatGeneral` for the significant `digits` (no trailing zeros) of a non-zero value
/// with the decimal exponent `exponent`: scientific when `exponent >= threshold` or
/// `exponent < -4` (scale = exponent + 1 > threshold or < −3), fixed-point otherwise.
fn write_general_layout(
    out: &mut String,
    digits: &str,
    exponent: i32,
    threshold: i32,
    lower_case: bool,
) {
    if exponent >= threshold || exponent < -4 {
        out.push_str(&digits[..1]);
        if digits.len() > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        let _ = write!(
            out,
            "{}{}{:02}",
            if lower_case { 'e' } else { 'E' },
            if exponent < 0 { '-' } else { '+' },
            exponent.unsigned_abs()
        );
    } else if exponent < 0 {
        out.push_str("0.");
        for _ in 0..(-exponent - 1) {
            out.push('0');
        }
        out.push_str(digits);
    } else {
        // the point goes after `exponent + 1` digits; pad with zeros if the digits run out
        let point = usize::try_from(exponent).unwrap_or(0) + 1;
        if digits.len() <= point {
            out.push_str(digits);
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

/// Writes the value as .NET `"E<decimals>"` (`lower_case`: `"e<decimals>"`): one digit, the
/// point (none when `decimals` is 0), `decimals` digits — the exact binary value rounded half
/// to even — then `E`, the exponent sign and at least three exponent digits:
/// `1.234560E+003`, `-0.000E+000`, `4.941E-324`.
pub(crate) fn write_exponential(out: &mut String, value: f64, decimals: usize, lower_case: bool) {
    if write_symbol(out, value) {
        return;
    }
    if value.is_sign_negative() {
        out.push('-');
    }
    let exact = decimals.min(EXACT_SIGNIFICANT_DIGITS);
    let scientific = format!("{:.*e}", exact, value.abs());
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    out.push_str(mantissa);
    out.extend(std::iter::repeat_n('0', decimals - exact));
    let _ = write!(
        out,
        "{}{}{:03}",
        if lower_case { 'e' } else { 'E' },
        if exponent < 0 { '-' } else { '+' },
        exponent.unsigned_abs()
    );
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

    fn exponential(v: f64, decimals: usize, lower_case: bool) -> String {
        let mut s = String::new();
        write_exponential(&mut s, v, decimals, lower_case);
        s
    }

    fn general(v: f64, digits: usize, lower_case: bool) -> String {
        let mut s = String::new();
        write_general(&mut s, v, digits, lower_case);
        s
    }

    /// The expected strings are the output of .NET 8 `double.ToString("E<k>",
    /// CultureInfo.InvariantCulture)` (2026-12-14); `tools/csharp-compat` checks E0/E3/E6/e3 in
    /// bulk.
    #[test]
    fn writes_the_dotnet_exponential_format() {
        let cases = [
            (0.0, 6, "0.000000E+000"),
            (-0.0, 6, "-0.000000E+000"),
            (1234.56, 6, "1.234560E+003"),
            (1234.5678, 3, "1.235E+003"),
            (1234.56, 0, "1E+003"),
            (-1.0, 3, "-1.000E+000"),
            (0.125, 6, "1.250000E-001"),
            (1e100, 3, "1.000E+100"),
            (1e-100, 3, "1.000E-100"),
            (f64::MAX, 3, "1.798E+308"),
            (5e-324, 3, "4.941E-324"),
            (5e-324, 0, "5E-324"),
            (1e21, 1, "1.0E+021"),
            // exact ties go to even
            (2.5, 0, "2E+000"),
            (1.5, 0, "2E+000"),
            (3.5, 0, "4E+000"),
            (1.25, 1, "1.2E+000"),
            (0.125, 1, "1.2E-001"),
            (12.5, 1, "1.2E+001"),
            // not exact: the stored value decides
            (0.00125, 1, "1.3E-003"),
            (4.35, 1, "4.3E+000"),
            (4.45, 1, "4.5E+000"),
            (2.675, 1, "2.7E+000"),
            (9.995, 2, "9.99E+000"),
            // the carry moves the exponent
            (9.9995, 2, "1.00E+001"),
            (9.995, 0, "1E+001"),
            (99999.5, 3, "1.000E+005"),
            (9.99999e-5, 3, "1.000E-004"),
            (0.95, 0, "9E-001"),
            // exact digits beyond 17
            (1234.56, 20, "1.23455999999999994543E+003"),
            (0.1, 20, "1.00000000000000005551E-001"),
            (f64::NAN, 3, "NaN"),
            (f64::NEG_INFINITY, 3, "-Infinity"),
        ];
        for (value, decimals, expected) in cases {
            assert_eq!(
                exponential(value, decimals, false),
                expected,
                "{value:e} E{decimals}"
            );
        }
        assert_eq!(exponential(1234.5678, 3, true), "1.235e+003");
        assert_eq!(exponential(-0.0, 6, true), "-0.000000e+000");
        assert_eq!(exponential(f64::INFINITY, 3, true), "Infinity");
    }

    /// The expected strings are the output of .NET 8 `double.ToString("G<k>",
    /// CultureInfo.InvariantCulture)` (2026-12-14); `tools/csharp-compat` checks
    /// G/G3/G7/G15/G17/R/g3 in bulk.
    #[test]
    fn writes_the_dotnet_general_format_with_a_precision() {
        let cases = [
            (0.0, 3, "0"),
            (-0.0, 3, "-0"),
            (1.0, 1, "1"),
            (-1.0, 3, "-1"),
            (1234.56, 3, "1.23E+03"),
            (1234.56, 5, "1234.6"),
            (1234.56, 17, "1234.5599999999999"),
            (1234.56, 20, "1234.5599999999999454"),
            (123.456, 3, "123"),
            (1.0 / 3.0, 3, "0.333"),
            (2.0 / 3.0, 15, "0.666666666666667"),
            (0.1, 17, "0.10000000000000001"),
            (0.1, 20, "0.10000000000000000555"),
            // exact ties go to even
            (1.25, 2, "1.2"),
            (0.125, 2, "0.12"),
            (12.5, 2, "12"),
            (2.5, 1, "2"),
            (3.5, 1, "4"),
            // not exact: the stored value decides
            (9.995, 3, "9.99"),
            (2.675, 3, "2.67"),
            (4.45, 2, "4.5"),
            (0.00125, 2, "0.0013"),
            // exponent form when the exponent after rounding is >= digits or < -4
            (125.0, 3, "125"),
            (1250.0, 3, "1.25E+03"),
            (999.5, 3, "1E+03"),
            (99.95, 3, "100"),
            (9.9995, 3, "10"),
            (9.995, 2, "10"),
            (99.95, 2, "1E+02"),
            (1e6, 7, "1000000"),
            (1e7, 7, "1E+07"),
            (1e15, 15, "1E+15"),
            (1e15, 16, "1000000000000000"),
            (1e16, 16, "1E+16"),
            (1e16, 17, "10000000000000000"),
            (1e17, 17, "1E+17"),
            (1e17, 20, "100000000000000000"),
            (0.0001, 3, "0.0001"),
            (1e-5, 3, "1E-05"),
            (1e-5, 17, "1.0000000000000001E-05"),
            (9.5e-5, 2, "9.5E-05"),
            (9.5e-5, 1, "0.0001"),
            (9.999e-5, 3, "0.0001"),
            (0.00015, 1, "0.0001"),
            (1.5e-5, 1, "2E-05"),
            (f64::MAX, 3, "1.8E+308"),
            (f64::MAX, 15, "1.79769313486232E+308"),
            (5e-324, 3, "4.94E-324"),
            (5e-324, 17, "4.9406564584124654E-324"),
            (f64::NAN, 3, "NaN"),
            (f64::INFINITY, 3, "Infinity"),
        ];
        for (value, digits, expected) in cases {
            assert_eq!(
                general(value, digits, false),
                expected,
                "{value:e} G{digits}"
            );
        }
        assert_eq!(general(1234.56, 3, true), "1.23e+03");
        assert_eq!(general(1e-5, 0, true), "1e-05");
        assert_eq!(general(1e17, 0, true), "1e+17");
        assert_eq!(general(1e16, 0, false), "10000000000000000");
        assert_eq!(
            general(1234.5678, 30, false),
            "1234.56780000000003383320290595"
        );
        assert_eq!(
            general(1e300, 30, false),
            "1.0000000000000000525047602552E+300"
        );
        assert_eq!(
            general(1234.5678, 400, false),
            "1234.567800000000033833202905952930450439453125"
        );
    }

    #[test]
    fn huge_exponential_and_general_precisions_do_not_panic() {
        let text = exponential(5e-324, 1000, false);
        assert_eq!(text.len(), 1007);
        assert!(text.starts_with("4.940656458412465441765687928682213723650598026143247644"));
        let (mantissa, exponent) = text.split_once('E').unwrap();
        assert_eq!(exponent, "-324");
        // 751 exact significant digits, then zeros (as .NET prints it)
        let exact = mantissa.trim_end_matches('0');
        assert_eq!(exact.len(), "4.".len() + 750);
        assert!(exact.ends_with("8682506419718265533447265625"));
        let text = exponential(1.5, 70_000, false);
        assert_eq!(text.len(), 70_007);
        // all exact digits, then the G threshold uses the requested digits, not the cap
        let text = general(1e300, 400, false);
        assert_eq!(text.len(), 301);
        assert!(text.starts_with("1000000000000000052504760255204420248704468581108159154915"));
        assert!(general(1e300, 999_999_999, false).len() == 301);
        assert_eq!(
            general(5e-324, 800, false).len(),
            "4.".len() + 750 + "E-324".len()
        );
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
