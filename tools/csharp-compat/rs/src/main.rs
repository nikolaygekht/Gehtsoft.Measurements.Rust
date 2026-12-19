//! The Rust half of the text compatibility check, see ../README.md.
//!
//! Reads the C# strings (`<dir>/cs-out.tsv`), compares them with the Rust ones, parses them
//! with Rust, and writes the Rust `NF` strings (`<dir>/rs-out.tsv`) for C# to parse. Exits
//! with 1 on any difference.
use gehtsoft_measurements::*;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The columns of `cs gen` after kind, unit and bits (the same list as `Formats` in
/// ../cs/Program.cs).
const FORMATS: [&str; 18] = [
    "NF", "ND", "N0", "N1", "N2", "N3", "F3", "E0", "E3", "E6", "e3", "G", "G3", "g3", "G7", "G15",
    "G17", "R",
];
/// The formats whose text must read back as exactly the same value.
const ROUND_TRIP: [&str; 4] = ["NF", "G", "G17", "R"];

#[derive(Default)]
struct Stats {
    lines: usize,
    format_diff: BTreeMap<&'static str, usize>,
    parse_fail: usize,
    examples: Vec<String>,
}

fn check<U: Unit>(f: &[&str], stats: &mut Stats, out: &mut String) {
    let unit = U::from_name(f[1]).expect("unit");
    let value = f64::from_bits(u64::from_str_radix(f[2], 16).unwrap());
    let m = unit.new(value);
    let example = |s: String, stats: &mut Stats| {
        if stats.examples.len() < 30 {
            stats.examples.push(s);
        }
    };
    for (i, &name) in FORMATS.iter().enumerate() {
        let format: Format = name.parse().expect("format");
        let cs = f[3 + i];
        let rs = m.format(format);
        if rs != cs {
            *stats.format_diff.entry(name).or_default() += 1;
            example(format!("{name} {:e}: C# {cs:?} Rust {rs:?}", value), stats);
        }
        // Rust reads every C# string; the round-trip formats must come back exactly
        match Measurement::<U>::parse(cs) {
            Ok(back) if back.unit() == unit => {
                if ROUND_TRIP.contains(&name)
                    && !(back.value().to_bits() == value.to_bits()
                        || (value.is_nan() && back.value().is_nan()))
                {
                    stats.parse_fail += 1;
                    example(
                        format!("{name} read back wrong: {cs:?} -> {:e}", back.value()),
                        stats,
                    );
                }
            }
            _ => {
                stats.parse_fail += 1;
                example(format!("Rust cannot read C# {name} {cs:?}"), stats);
            }
        }
    }
    let _ = writeln!(out, "{}\t{}\t{}\t{}", f[0], f[1], f[2], m);
    stats.lines += 1;
}

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let text = std::fs::read_to_string(format!("{dir}/cs-out.tsv")).unwrap();
    let mut stats = Stats::default();
    let mut out = String::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        // the kind is the C# enum name, which is also the Rust one
        macro_rules! dispatch {
            ($($kind:ident),+) => {
                match f[0] {
                    $(stringify!($kind) => check::<$kind>(&f, &mut stats, &mut out),)+
                    _ => panic!("unknown kind: {line}"),
                }
            };
        }
        dispatch!(
            AccelerationUnit,
            AngularUnit,
            AreaUnit,
            AreaDensityUnit,
            DensityUnit,
            DistanceUnit,
            EnergyUnit,
            ForceUnit,
            GasConsumptionUnit,
            MomentumUnit,
            PowerUnit,
            PressureUnit,
            RotationalSpeedUnit,
            SolidAngularUnit,
            TemperatureUnit,
            TimeUnit,
            TorqueUnit,
            VelocityUnit,
            VolumeUnit,
            WeightUnit
        );
    }
    std::fs::write(format!("{dir}/rs-out.tsv"), out).unwrap();
    println!("lines: {}", stats.lines);
    println!("format differences (Rust vs C#): {:?}", stats.format_diff);
    println!("Rust failed to read C# strings: {}", stats.parse_fail);
    for e in &stats.examples {
        println!("  {e}");
    }
    if !stats.format_diff.is_empty() || stats.parse_fail > 0 {
        std::process::exit(1);
    }
}
