# gehtsoft-measurements (Rust)

Rust port of the C# `Gehtsoft.Measurements` library (`../../Gehtsoft.Measurements`, baseline
**1.1.19 @ `f03115f`**): strongly-typed physical measurements that **keep the unit they were
created in** (`100yd` stays yards), convert between units with exactly the same floating-point
operations as the C# library, and parse/format the `"<value><unit>"` text form (`"100yd"`,
`"2600ft/s"`, `"1e3m"`).

Consumer: `../BallisticCalculator` (path dependency during development).
License: LGPL-2.1-or-later. The repository is public (github.com/nikolaygekht/Gehtsoft.Measurements.Rust).
Environment, build commands and shared conventions: `../CLAUDE.md`.

Status: **phases 1–7 done** (core, all 20 C# unit kinds, parse/format with
the .NET `NF`/`ND`/`N`/`F`/`E`/`G`/`R` formats, serde, all of `MeasurementMath` and the
aggregation, `OleDate` points in time), the README and the documentation site; phase 7 = the
C# 1.1.19 update, **released 0.1.1** (2026-12-19, tag `v0.1.1`) — see `CLAUDE/PLAN0.md`.
**Released 0.1.0** (2026-12-14): public repo, tag `v0.1.0`, GitHub Release with the `cargo
package` `.crate` attached; the calculator depends on this tag. Not on crates.io yet (`publish =
false`). Small open items: `homepage` equals `repository` in `Cargo.toml` (cargo warns); the
packaged tests need the excluded `tests/data`.

## Layout

- `src/conversion.rs` — `ConversionOp`/`Conversion`: port of `CodeGenerator.cs` arithmetic.
- `src/unit.rs` — `Unit` trait, `UnitInfo` (any number of alternative names), `define_units!`
  macro and its compile-time checks.
- `src/measurement.rs` — `Measurement<U>`: conversion, operators, tolerance comparison.
- `src/number.rs` — `f64` read/write in the .NET invariant grammar and layouts; public as
  `dotnet::{parse_float, to_string, to_fixed, to_exponential, to_general}` (`src/dotnet.rs`)
  for the calculator.
- `src/text.rs` — `Measurement::parse`/`FromStr`, `Format` (`NF`, `ND`, `N`, `F`, `E`, `G`,
  `R`), `format`, `Display`.
- `src/oledate.rs` — `OleDate`, a point in time as an OLE Automation date, stored as .NET
  `DateTime.Ticks` (100 ns since 0001-01-01); .NET `FromOADate`/`ToOADate`/`AddMilliseconds`/
  `TotalMilliseconds` ported literally, ISO 8601 text (`…ss.FFFFFFF`), Julian Date, serde.
- `src/math.rs` — C# `MeasurementMath` (methods: sign, abs, sqrt, pow, min, max, clamp, .NET
  `round`, angle trigonometry; free functions across kinds: velocity, travel time, energy, area,
  volume, pressure, power, force, density, weight) and the aggregation (`Sum`, `AverageExt`).
- `src/serde_impl.rs` — serde (feature `serde`, default on): a `Measurement` as its
  full-precision string `"100yd"` (reads the C# `{"value":"100yd"}` object too), the unit enums
  as their names, `serde_unit` for unit enums declared with `define_units!`.
- `src/typescript.rs` — TypeScript declarations of the measurement strings (used by the
  calculator wasm crate).
- `src/units/*.rs` — one file per C# unit enum (`DistanceUnit.cs` → `distance.rs`); the
  tables were generated from the C# sources and are checked by the tool below.
- `tests/` — ported C# xUnit tests; `tests/core.rs` re-declares the C# `TestUnit` with the
  public macro (covers every conversion op and macro use from outside the crate);
  `tests/common` has `for_every_kind!`, which runs a generic check for all 20 kinds;
  `tests/oledate.rs` checks `OleDate` bit for bit against the .NET dump
  `tests/data/oledate.tsv` (regenerate it with `tools/csharp-compat`, `cs oledate`).
- `README.md` — the human-readable introduction; its Rust examples are doctests.
- `doc/` — the docgen documentation (see `doc/README.md`); `doc/publish.bat` (Windows, .NET SDK)
  builds it into `docs/` (committed, GitHub Pages). Rebuild and commit `docs/` after an API change.
- `tools/compare-unit-tables.js` — compares a C# unit enum with its Rust table (names by code
  point, accuracy, ops, factors). Run it for every new or changed unit file.
- `tools/csharp-compat/` — two-way text compatibility check against the real C# library
  (needs .NET on Windows); see its README.

## Why not an existing crate

There is no units library in Rust's std. `uom` and `measurements` normalize to base/SI units
internally, so the original unit is lost and the conversion arithmetic differs from C#;
`dimensioned` is a type-level design that is hard to extend; `Qty` (0.2, generated from .NET
UnitsNet definitions) was not examined in detail. None was found to parse `"100yd"`. The calculator's results and the C# file
formats depend on all three properties, hence a dedicated port.

## Key facts to preserve (from the C# source)

- A unit's conversion is **one or two arithmetic steps to the base unit**
  (`[Conversion(op1, f1, op2, f2)]`); from-base applies the inverse ops in reverse order
  (`CodeGenerator.cs` `ToBaseExpression`/`FromBaseExpression`). `Convert(v, from, to)` returns `v`
  unchanged when `from == to`, else `FromBase(ToBase(v, from), to)`.
- Constants are copied **verbatim**, including the C# π approximation `3.14159265358979` and
  `6.28318530717958` in `AngularUnit` (not `std::f64::consts::PI`).
- Equality/ordering are **tolerance-based**: compare in the base unit, equal when
  `|v1 − v2| ≤ 1e-12 · max(|v1|, |v2|)`; hash quantizes to 10 significant digits.
- Parse: the **longest unit name that ends the text wins**, retrying shorter names if the
  remainder is not a number (keeps `mrad` vs `rad`, `in/100yd` unambiguous); number grammar =
  .NET `NumberStyles.Float | AllowThousands`, invariant culture only.
- Format: `"NF"` = all digits (.NET shortest round-trip), `"ND"` = `"N<default accuracy>"`,
  `"N<k>"` = fixed decimals **with `,` group separators** (.NET `N` format). Text = value + unit
  name, no space.
