# Gehtsoft Measurements for Rust

Physical values that **remember their unit**. A distance of 300 yards stays 300 yards until you
ask for it in meters; you can add feet to meters, compare grains with grams, read `"2600ft/s"`
from a file and write `"91.44m"` back — and nothing silently turns into a bare number.

```rust
use gehtsoft_measurements::*;

fn main() -> Result<(), Error> {
    let range = DistanceUnit::Yard.new(300.0);
    assert_eq!(range.to_string(), "300yd");                   // still yards
    assert!((range.value_in(DistanceUnit::Meter) - 274.32).abs() < 1e-9);

    let total = range + DistanceUnit::Meter.new(100.0);      // in the unit of the left side
    assert_eq!(total.unit(), DistanceUnit::Yard);
    assert!(DistanceUnit::Yard.new(1.0) == DistanceUnit::Inch.new(36.0));

    let velocity: Velocity = "2600ft/s".parse()?;
    assert_eq!(velocity.to(VelocityUnit::MetersPerSecond).format(Format::Fixed(1)), "792.5m/s");
    Ok(())
}
```

This is the Rust port of the C# library
**[Gehtsoft.Measurements](https://github.com/gehtsoft-usa/Gehtsoft.Measurements)** (1.1.19). It
uses the same units, the same conversion arithmetic and the same text form, so values written by
one are read by the other exactly. It was ported for, and is used by, the
[ballistic calculator for Rust, JavaScript and C](https://github.com/nikolaygekht/BallisticCalculator.Rust).

## What you get

- **18 kinds of measurement, 162 units**: distance, velocity, angle (including the shooter's MOA,
  mrad, NATO mil, inches per 100 yards), weight, energy, pressure, temperature, time, area,
  volume, density, force, power, torque, acceleration, rotational speed, solid angle and fuel
  consumption.
- **Arithmetic and comparison** across the units of one kind: `+`, `-`, `*` and `/` by a number,
  the ratio of two measurements, `==` and `<` by the physical value (with the C# tolerance).
- **Text** in the .NET style: `"100yd"`, `"1,000.5 m"`, `"1e3m"`; formatted with the .NET numeric
  formats `NF` (all digits), `ND` (the unit's default accuracy), `N<k>`, `F<k>`, `E<k>`, `G<k>`,
  `R` — character for character as .NET formats them.
- **Math**: absolute value, sign, square root, power, min, max, clamp, .NET rounding,
  trigonometry of angles, and formulas that combine kinds (velocity from distance and time,
  kinetic energy, force, density, power, ...); sum and average of a sequence.
- **Points in time**: `OleDate`, the date-and-time of Excel, VB6 and COM, stored as .NET
  `DateTime` ticks, with durations as measurements.
- **JSON** through serde (a measurement is its text, `"100yd"`), and TypeScript declarations of
  the measurement strings for WebAssembly front ends.
- **Your own units**: declare an enum with `define_units!` and it gets everything above.

Nothing here panics on bad input: parsing and every check that can fail return a `Result`.

## A few more things it does

```rust
use gehtsoft_measurements::*;
use gehtsoft_measurements::math::{self, AverageExt};

fn main() -> Result<(), Error> {
    // formats: the .NET numeric format strings
    let d = DistanceUnit::Foot.new(1234.5);
    assert_eq!(d.format(Format::Number(2)), "1,234.50ft");
    assert_eq!(d.format("E3".parse()?), "1.234E+003ft"); // an exact tie goes to even, as in .NET
    assert_eq!(format!("{:.1}", d), "1,234.5ft");

    // math
    let energy = math::kinetic_energy(WeightUnit::Grain.new(168.0), VelocityUnit::FeetPerSecond.new(2700.0));
    assert_eq!(energy.to(EnergyUnit::FootPound).format(Format::Fixed(0)), "2719ft·lb");
    let shots = [DistanceUnit::Inch.new(1.5), DistanceUnit::Centimeter.new(2.0), DistanceUnit::Inch.new(0.5)];
    let average = shots.iter().average().unwrap();             // in inches, the first one's unit
    assert_eq!(average.format(Format::Fixed(3)), "0.929in");

    // points in time
    let shot = OleDate::from_parts(2026, 12, 14, 9, 30, 0, 0)?;
    assert_eq!(shot.to_string(), "2026-12-14T09:30:00");
    let later = (shot + TimeUnit::Minute.new(90.0))?;
    assert_eq!(later.to_string(), "2026-12-14T11:00:00");
    assert_eq!((later - shot).value_in(TimeUnit::Hour), 1.5);
    Ok(())
}
```

Declaring your own units — one line per unit: its name (and optional alternative names), the
default number of decimals, and the conversion to the base unit:

```rust
use gehtsoft_measurements::*;

define_units! {
    /// Units of weight for a recipe.
    pub enum RecipeWeight {
        /// The base unit.
        Gram: "g", 0 => Base;
        /// 1 kg = 1000 g.
        Kilogram: "kg", 3 => Multiply(1000.0);
        /// An ounce.
        Ounce: "oz", 2 => Multiply(28.349523125);
    }
}

fn main() -> Result<(), Error> {
    let flour: Measurement<RecipeWeight> = "1.5kg".parse()?;
    assert_eq!(flour.to(RecipeWeight::Gram).to_string(), "1500g");
    Ok(())
}
```

## Documentation

The documentation site — a guide, the tables of every unit, the API reference — is in
[`docs/`](docs/) and is published at <https://nikolaygekht.github.io/Gehtsoft.Measurements.Rust/>.
Its sources are in [`doc/`](doc/README.md). `cargo doc --open` gives the rustdoc of the crate.

## Using it

Add the crate from git (it is not on crates.io yet), Rust 1.100 or newer:

```toml
[dependencies]
gehtsoft-measurements = { git = "https://github.com/nikolaygekht/Gehtsoft.Measurements.Rust", tag = "v0.1.1" }
```

The cargo feature `serde` (on by default) adds the serde support; turn it off with
`default-features = false`.

## Compatibility with the C# library

- The same 201 units of the 20 C# kinds, with the same names (alternative names included),
  default accuracies and conversion factors (the tables are checked against the C# sources).
- Conversions use the same floating-point operations in the same order.
- The text form is checked against the real C# library in both directions: for every unit and
  thousands of values (random, special and rounding-boundary ones) the Rust output of 18 formats is
  character-identical to the C# output, Rust reads every C# string, and C# reads every Rust string
  back to the same bits.
- The C# unit tests are ported with their data.
- Not ported: `DecimalMeasurement` (the `decimal` version), cultures (the invariant format only),
  the custom .NET format patterns such as `0.00`, the operator interfaces of .NET generic math.

## Building and testing

```sh
cargo test                                    # the ported C# tests, round trips, doctests
cargo test --no-default-features              # without serde
cargo clippy --all-targets -- -D warnings
```

`tools/csharp-compat/` checks the text compatibility against the C# library (needs .NET), and
`tools/compare-unit-tables.js` compares the unit tables with the C# sources.

## The family

- **C#** — [Gehtsoft.Measurements](https://github.com/gehtsoft-usa/Gehtsoft.Measurements), the
  original (NuGet `Gehtsoft.Measurements`).
- **Rust** — this repository.
- Its main user: the ballistic calculator —
  [C#](https://github.com/gehtsoft-usa/BallisticCalculator1),
  [Rust, JavaScript and C](https://github.com/nikolaygekht/BallisticCalculator.Rust) (with its
  [documentation](https://nikolaygekht.github.io/BallisticCalculator.Rust/)).

## License

LGPL 2.1 or later, like the C# library: use it in any software, including commercial; changes to
the library itself must be published. See [`LICENSE`](LICENSE). The code is provided "as is",
without warranty of any kind.
