//! TypeScript declarations for measurements passed to JavaScript as strings.
//!
//! A measurement crosses the JS boundary in its text form (`"100yd"`); these functions generate
//! the matching types from the unit tables, so the declarations can never drift from the Rust
//! side:
//!
//! ```
//! use gehtsoft_measurements::{TemperatureUnit, typescript};
//!
//! let ts = typescript::declarations::<TemperatureUnit>("Temperature");
//! assert!(ts.contains(r#"export type TemperatureUnitName = "°F" | "F" | "°C""#));
//! assert!(ts.contains("export type TemperatureString = `${number}${TemperatureUnitName}`;"));
//! ```
//!
//! `${number}` accepts what TypeScript considers a number (`100`, `-1.5`, `1e3`); the parser
//! accepts more (`1,234.5`), which the type then rejects — the types describe what to write, not
//! everything that is read.

use std::fmt::Write;

use crate::unit::Unit;

/// A TypeScript string literal: `"…"` with `\` and `"` escaped (unit names are otherwise plain
/// text, non-ASCII included).
fn literal(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

/// The declarations for one unit kind, named after `kind` (e.g. `"Distance"`):
///
/// - `<kind>UnitName` — every name a unit of the kind is written or parsed with (primary and
///   alternative names, in declaration order);
/// - `<kind>String` — `` `${number}${<kind>UnitName}` ``, the text form of a measurement.
pub fn declarations<U: Unit>(kind: &str) -> String {
    let names: Vec<String> = U::units()
        .iter()
        .flat_map(|info| info.names())
        .map(literal)
        .collect();
    let rust_type = std::any::type_name::<U>()
        .rsplit("::")
        .next()
        .unwrap_or(kind);
    // an example of the text form: 100 in the base unit, e.g. `"100in"` for distances
    let example = format!("100{}", U::BASE.name());
    let mut out = String::new();
    let _ = writeln!(
        out,
        "/** The name of a unit of `{kind}` measurements (`{rust_type}` on the Rust side). */"
    );
    let _ = writeln!(out, "export type {kind}UnitName = {};", names.join(" | "));
    let _ = writeln!(
        out,
        "/** A `{kind}` measurement as text: a number followed by a unit name, e.g. `{}`. */",
        literal(&example)
    );
    let _ = writeln!(
        out,
        "export type {kind}String = `${{number}}${{{kind}UnitName}}`;"
    );
    out
}

/// [`declarations`] for every unit kind of the crate, under the names of the type aliases
/// (`Distance`, `Velocity`, …).
pub fn all_declarations() -> String {
    use crate::units::*;
    [
        declarations::<AccelerationUnit>("Acceleration"),
        declarations::<AngularUnit>("Angle"),
        declarations::<AreaUnit>("Area"),
        declarations::<AreaDensityUnit>("AreaDensity"),
        declarations::<DensityUnit>("Density"),
        declarations::<DistanceUnit>("Distance"),
        declarations::<EnergyUnit>("Energy"),
        declarations::<ForceUnit>("Force"),
        declarations::<GasConsumptionUnit>("GasConsumption"),
        declarations::<MomentumUnit>("Momentum"),
        declarations::<PowerUnit>("Power"),
        declarations::<PressureUnit>("Pressure"),
        declarations::<RotationalSpeedUnit>("RotationalSpeed"),
        declarations::<SolidAngularUnit>("SolidAngle"),
        declarations::<TemperatureUnit>("Temperature"),
        declarations::<TimeUnit>("Time"),
        declarations::<TorqueUnit>("Torque"),
        declarations::<VelocityUnit>("Velocity"),
        declarations::<VolumeUnit>("Volume"),
        declarations::<WeightUnit>("Weight"),
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DistanceUnit;

    #[test]
    fn escapes_quotes_and_backslashes() {
        assert_eq!(literal("in"), r#""in""#);
        assert_eq!(literal("\""), r#""\"""#);
        assert_eq!(literal("'''"), r#""'''""#);
        assert_eq!(literal(r"a\b"), r#""a\\b""#);
        assert_eq!(literal("µm"), "\"µm\"");
    }

    #[test]
    fn distance_declarations() {
        let ts = declarations::<DistanceUnit>("Distance");
        assert!(ts.contains(
            r#"export type DistanceUnitName = "ln" | "'''" | "rln" | "in" | "\"" | "ft" | "'" | "yd""#
        ));
        assert!(ts.contains("export type DistanceString = `${number}${DistanceUnitName}`;"));
        assert!(ts.contains("(`DistanceUnit` on the Rust side)"));
        assert!(ts.contains(r#"e.g. `"100in"`"#));
    }

    #[test]
    fn every_kind_is_declared() {
        let ts = all_declarations();
        assert_eq!(ts.matches("export type ").count(), 2 * 20);
    }
}
