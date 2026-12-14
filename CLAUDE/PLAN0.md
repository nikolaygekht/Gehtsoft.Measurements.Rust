# PLAN0 — port Gehtsoft.Measurements to Rust

Written 2026-12-12. Baseline: C# **1.1.18 @ `bc3ce7c`** (565 tests, 17 unit enums, ~160 units).
The "Decisions" table was confirmed by the user; everything below it ("Design" onward) is
Claude's proposal, not yet reviewed in detail — raise deviations rather than treat it as settled.

## Decisions (confirmed by the user)

| Topic | Decision |
|---|---|
| Repository | Separate repo `BallisticCalculator.Rust/measurements`, crate `gehtsoft-measurements` |
| Scope | **Everything** in the C# library except the items in "Not ported" below |
| Number type | `f64` only — `DecimalMeasurement<T>` is **not** ported |
| Cross-dimension operators (`Distance / Time → Velocity`) | **Not** added; the plain `MeasurementMath` functions (`kinetic_energy`, `velocity`, …) are ported as functions |
| Culture | Invariant only (no `CultureInfo`/`IFormatProvider` equivalents) |
| Time | New `TimeUnit` measurement (not in C#) for durations, `f64` value, base = **millisecond** (changed from second by the user 2026-12-13). Points in time: `OleDate(f64)` — OLE Automation date like VB6/Excel (days since 1899-12-30, time of day in the fraction), see "Points in time" below |
| Toolchain | Pinned in `rust-toolchain.toml` to **1.100.1** (2026-12-13); GitHub Actions CI deferred |
| JS / TypeScript | Measurements cross the JS boundary **as strings** (`"100yd"`); TS gets template-literal types generated from the unit tables, e.g. ``type DistanceString = `${number}${"m" \| "yd" \| …}` `` |
| Unit declaration (2026-12-13) | `define_units!` is a plain `macro_rules!` macro, no proc-macro crate |
| API (2026-12-13) | `Measurement::new(v, u)`, `.value()`, `.unit()`, `.value_in(u)`, `.to(u)`, sugar `DistanceUnit::Yard.new(100.0)`; **no** `100.0.as_(Yard)` |
| Comparison (2026-12-13) | `PartialEq`/`PartialOrd` with the C# tolerance; **no** `Eq`/`Ord`/`Hash` — a measurement cannot be a `HashMap`/`BTreeMap` key |
| Errors (2026-12-13, Claude's call — user delegated) | One crate-wide `Error` enum (`thiserror`), variants added as needed (`UnknownUnit`, later parse errors); no separate `ParseError` type |
| Accuracy vs. C# (2026-12-13) | **Bit-exact agreement with C# is not required** — no golden-data generator. Conversions pass when the ported C# tests pass and every value survives a round trip through every unit pair. What **must** hold exactly: text serialization round trip (`parse(format(m))` gives the same value and unit) |
| Text compatibility with C# (2026-12-13) | Both ways: Rust reads what C# writes (the parser accepts the .NET `Float \| AllowThousands` invariant grammar), and C# reads what Rust writes (the formatter emits only forms `double.Parse` accepts). Character-for-character identical output is not required |
| Serde (2026-12-13, Claude's call — user delegated) | Optional cargo feature `serde`, **on by default** (the calculator's file formats need it); added in phase 4 |

## Design

As implemented in phase 1 (`src/unit.rs`, `src/measurement.rs`):

```rust
pub trait Unit: Copy + Eq + Hash + Debug + 'static {
    const BASE: Self;
    fn units() -> &'static [UnitInfo<Self>];   // declaration order
    fn info(self) -> &'static UnitInfo<Self>;  // name, alternative_name, default_accuracy, conversion
    // provided: name, alternative_name, default_accuracy, conversion, to_base, from_base,
    //           from_name(&str) -> Option<Self>, new(self, v) -> Measurement<Self>
}

#[derive(Clone, Copy, Debug)]
pub struct Measurement<U: Unit> { value: f64, unit: U }
pub type Distance = Measurement<DistanceUnit>;   // aliases for every kind
```

- **`define_units!` macro** (public, so consumers can declare their own unit enums — the C#
  "consumer-defined enums" extension point). One line per unit: name(s), default accuracy, and the
  conversion with the C# operation names — `Base | Add(f) | Subtract(f) | SubtractFromFactor(f) |
  Multiply(f) | Divide(f) | DivideFactor(f) | Negate | Tan | Atan | Custom(to_fn, from_fn)` —
  with an optional second op. It generates the enum and a static per-unit table
  (`UnitInfo`: names, accuracy, `Conversion`). Replaces `UnitAttribute`, `ConversionAttribute`,
  `CodeGenerator` and the reflection-based custom-type lookup. A `const` check in the expansion
  turns the `UnitUtils.GetBase`/`AddParseName` runtime errors into **compile errors**: exactly
  one `Base`, no duplicate names, `Base`/`Custom` not combined with a second op.
- **API naming** (`in` is a Rust keyword): `Measurement::new(v, u)`, `.value()`, `.unit()`,
  `.value_in(u) -> f64`, `.to(u) -> Measurement`, `Measurement::convert(v, from, to)`,
  `Measurement::zero()`, `Unit::new(v)` sugar (`DistanceUnit::Yard.new(100.0)`), tuple
  conversions `From<(f64, U)>` both ways (C# `Tuple` / value-tuple operators). `.abs()`,
  `.round(digits)`, `.sign()` belong to `MeasurementMath` (phase 4; `.round` must follow .NET
  `Math.Round(double, int)`, banker's rounding — not `f64::round`).
- **Operators**: `+`/`-` (rhs converted into lhs unit), `*`/`/` by `f64` (both sides for `*`),
  `M / M → f64`, unary `-`, plus the `…Assign` forms. `PartialEq`/`PartialOrd` with the C#
  tolerance; **no** `Eq`/`Ord`/`Hash` (the tolerance is not transitive, and `HashMap` needs
  `Eq`). The C# 10-significant-digit hash quantization is not needed without `Hash`.
  NaN/∞ follow **Rust `f64` semantics** (user, 2026-12-13: "as is customary in Rust"; not a
  practical case): the tolerance applies to two finite values only, otherwise `f64::partial_cmp`
  — ∞ equals only the same ∞, NaN is unordered and unequal to itself. This deliberately drops
  two C# behaviours: NaN == NaN sorted below everything, and ±∞ equal to every number (C#'s
  tolerance becomes infinite). There is no `compare_to`; use `partial_cmp`. Test
  `nan_and_infinity_compare_as_f64`.
- **Parsing** (`src/text.rs`, `src/number.rs`): `FromStr` + `Measurement::parse(&str)` →
  `Result<_, Error::InvalidMeasurement>`. `TryParseInternal` ported (longest-suffix-with-retry);
  the number reader implements the .NET invariant `Float | AllowThousands` grammar (white space
  around, one sign with no space after it, `,` only after a digit and before `.`, exponent
  digits required or the `e` is garbage, trailing NULs, `Infinity`/`NaN` symbols
  case-insensitive) and feeds a clean string to `f64::from_str`.
- **Formatting**: `Format` enum `Full` (`"NF"`/`""`), `DefaultAccuracy` (`"ND"`), `Number(k)`
  (`"N<k>"`), `Fixed(k)` (`"F<k>"`), also `FromStr` from those strings; `m.format(Format)`.
  `Display`: `{}` = `Full`, `{:.k}` = `Number(k)` (like C# `{m:Nk}` — **with** `,` group
  separators; confirmed by the user 2026-12-13: "as in C#"), width/fill/
  align honoured. Precisions above what `format!` allows (65 535) are padded with zeros by
  hand (an `f64` has at most 1074 exact decimals), so no format string can panic. `Full` = Rust shortest round-trip digits laid out like .NET 8 `double.ToString()`
  (exponent form `d.dE+XX` when the decimal exponent is < −4 or ≥ 17 — 17, not 15, measured on
  real .NET); `N`/`F` = Rust exact fixed-point plus `,`. **Rounding is as in C# (user,
  2026-12-13)**: the exact stored binary value is rounded (`1.2345` is `1.23449999…` → `N3` =
  `1.234`), exact ties go to even (`1.25` → `1.2`, `2.5` → `2`, `3.5` → `4`) — .NET Core
  3.0+/.NET 8 behaviour (.NET Framework and Excel round a 15-digit approximation instead and
  give `1.235`). The boundaries are pinned by `rounds_at_the_boundaries_exactly_as_dotnet`
  (`src/number.rs`, expected strings taken from .NET 8) and checked in bulk by
  `tools/csharp-compat` (exact and near ties for `N0`…`N3`). ±∞/NaN as
  `Infinity`/`-Infinity`/`NaN`. Other .NET format strings (`E`, `G`, custom) are deferred to
  phase 6 (`Error::InvalidFormat` until then); the calculator only uses `NF` for files.
  Verified 2026-12-13 against the real C# library (`tools/csharp-compat/`, rerun it in phase
  3 for the new kinds): for 37 units ×
  2002 values (random bit patterns, specials, midpoints) Rust's `NF`/`ND`/`N3`/`F3` output was
  **character-identical** to C#'s, Rust read every C# string (`NF` bit-exact), and C# read every
  Rust `NF` string bit-exact. In the test suite: `text_round_trips_for_every_unit`
  (`tests/text.rs`), 3000 values per unit.
- **Serde** (feature `serde`, default on; ✅ done, see phase 4): serialize as the `"NF"` string,
  deserialize via parse — matches the opt-in C# `MeasurementJsonConverter`; the default C#
  `{"value":"…"}` object form is read too.
- **`MeasurementMath`** → free functions / methods: `sin`/`cos`/`tan` on angles,
  `asin`/`acos`/`atan` → angle, `sqrt`/`pow`/`abs`/`min`/`max`/`clamp`/`round`, and the
  cross-kind helpers (`kinetic_energy`, `velocity`, `acceleration`, `travel_time`,
  `distance_traveled`, `rectangle_area`, `rectangular_prism_volume`, `pressure`, `power`,
  `force`, `density`, `weight`) — durations as `Measurement<TimeUnit>` instead of `TimeSpan`.
- **Aggregation** (`MeasurementEnumerableExtensions`): `sum`/`average` over iterators (result in
  the first element's unit), via an extension trait.
- **TypeScript support** — ✅ done early (2026-12-13, for the calculator's phase 0b; uncommitted):
  module `typescript` (`src/typescript.rs`), **no** cargo feature (plain string building, no
  dependencies). `declarations::<U>("Distance")` emits `DistanceUnitName` (union of every
  primary and alternative name) and ``DistanceString = `${number}${DistanceUnitName}` ``;
  `all_declarations()` covers all 18 kinds. Used by the calculator wasm crate's `build.rs`;
  `tsc` there confirms wrong units are rejected.
- `#![no_std]`-friendliness is **not** a goal; wasm32-unknown-unknown with std is enough, but
  `cargo check --target wasm32-unknown-unknown` runs from phase 1 on, so a dependency that does not
  build for wasm is caught immediately.

## Not ported

`DecimalMeasurement<T>` and its math; `UnitEnumValidator` + `UnitValidation*` (the macro makes
those mistakes impossible or a compile error; anything left is covered by unit tests); span/UTF-8
formatting interfaces (`fmt::Write` already writes without intermediate allocation); culture
handling; `[Obsolete]` members (e.g. `DensityUnit.OuncesPerCubicFeet` — it no longer parses in C#
either); generic-math operator interfaces. (The other .NET numeric formats are **deferred**,
not dropped — see phase 6.)

## Verification

1. **Port the C# tests** (xUnit, `../../Gehtsoft.Measurements/Gehtsoft.Measurements.Test`):
   per-unit conversion tests, core-class, parse syntax, format, JSON, math, aggregation,
   consumer-defined units. Skip decimal, allocation and validator tests.
2. **Round trips** (replaces the C# golden data, which was dropped 2026-12-13):
   - conversions: every value through every `(from, to)` pair and back equals itself
     (`conversions_round_trip_for_every_unit_pair` in `tests/units.rs`; extend the call list
     with each new kind);
   - text: `parse(format(m))` round trip as described under "Formatting".
3. **Unit tables vs. C# source**: `node tools/compare-unit-tables.js <C# enum file> <Rust file>`
   for every unit file — names by code point (catches `µ` U+00B5 vs `μ` U+03BC, `°` U+00B0 vs
   `º` U+00BA), alternative names, accuracy, ops and factors.

## Phases

1. ✅ (2026-12-13) **Skeleton**: `Cargo.toml` (edition 2024, LGPL-2.1-or-later), `Unit` trait, `define_units!`,
   `Measurement<U>` core (construction, conversion, operators, comparison), `DistanceUnit` +
   `AngularUnit` + `TemperatureUnit` (these use only Multiply/Divide/Add/Subtract/Atan; the
   other ops — SubtractFromFactor, DivideFactor, Negate, Tan, Custom — are covered by porting the
   C# test-only `TestUnit` as an integration test, which also proves the macro works from
   outside the crate). Tests.
2. ✅ (2026-12-13) **Parse and format** (.NET-grammar number reader,
   `NF`/`ND`/`N<k>`/`F<k>` formatting) + text round-trip tests; ported `ParseSyntaxTest`,
   `SpanParseTest`, `FormatTest`, text parts of `CoreClassesTest`/`TemperatureTest`/
   `UnitNamesTest`/`ReadmeSampleTest` (minus culture-specific and gas-consumption cases, the
   latter come with phase 3). (The former phase 2, the C# golden generator, was dropped 2026-12-13.)
3. **All 17 unit enums** + `TimeUnit` + `OleDate`; table comparison and conversion round
   trips for every kind.
   - ✅ (2026-12-13, uncommitted) the 14 remaining C# enums (155 units in all 17 kinds; the 5
     `[Obsolete]` members not ported). Tables **generated** from the C# sources by a one-off
     script (not kept), C# doc slips fixed by hand (`AreaUnit` "units of volume", `Pound`
     "points", `SquareMinute` "square degree", …); C# names kept, `BTU` and `kWh` with an
     `allow`. Checks: `compare-unit-tables.js` 17/17, ported per-kind C# tests
     (`tests/kinds.rs`), conversion and text round trips for every kind (`for_every_kind!` in
     `tests/common`), `tools/csharp-compat` 930 155 lines × 7 formats, rounding boundaries included — Rust output character-identical
     to C#, both sides read each other's strings exactly.
   - ✅ (2026-12-13, uncommitted) `TimeUnit` (not in C#): base **millisecond** (user's
     decision; the C# calculator stores durations as `TimeSpan.TotalMilliseconds`), units
     `ns`, `µs`/`us`, `ms`, `s`, `min`, `h`, `d`; alias `Time`. Not in `tools/csharp-compat`
     (C# has no counterpart).
   - ⏸ `OleDate`: **deferred until the calculator is done** (user, 2026-12-13) — see
     "Points in time"; it moves to phase 6 together with the `E`/`G` formats.
4. **MeasurementMath, aggregation, serde (both converters)**, remaining ported tests. (Already
   done for the calculator, 2026-12-13, `src/math.rs`: angle `sin`/`cos`/`tan`, `atan`/`asin`/`acos`,
   `abs`, `kinetic_energy`.)
   ✅ **Serde part done** (2026-12-13, uncommitted; for the calculator's phase 5), `src/serde_impl.rs`,
   feature `serde` (default on): a `Measurement` is written as its bare full-precision string
   (`"100yd"`, `Format::Full` — the C# `MeasurementJsonConverter` form, the only one written);
   reading accepts that string and also the default C# `System.Text.Json` object form
   `{"value":"100yd"}` (other properties ignored; binary formats read only the string). The unit
   enums of the crate are (de)serialized as their primary name (reading accepts alternative
   names, `"\""` for inches); for unit enums a consumer declares with `define_units!`,
   `#[serde(with = "gehtsoft_measurements::serde_unit")]` does the same. Tests:
   `tests/serde.rs` (port of the C# `JsonConverterTest`, the unit enums, the JSON round trip of
   every kind). Still open in phase 4: the rest of `MeasurementMath`, aggregation.
5. ~~TypeScript `.d.ts` generator~~ (done early, see Design); rustdoc; README; clippy/fmt clean.
6. **Deferred until the calculator is done** (user, 2026-12-13): the remaining .NET numeric
   format strings — at least `E<k>` (exponent, `1.235E+003`: three-digit exponent) and
   `G<k>`/`G` (general), possibly `R` and custom patterns (`0.00`, `#,##0`) — as `Format`
   variants with `FromStr`, verified with `tools/csharp-compat` (add them to `gen`).
   Also `OleDate` (points in time, see below).

Phase 1–3 are what `BallisticCalculator` needs to start; 4–5 can overlap with its early phases;
6 comes after the calculator.
The `.d.ts` generator is exercised early by the calculator's JS vertical slice (its phase 0b).

## Points in time (decided 2026-12-12)

The user chose the **OLE Automation date** — the VB6/VBA/Excel/COM `Date` double (after
comparing it with the astronomical Julian Date, which starts days at noon from 4713 BC). Design:

- `OleDate(f64)`: whole part = days since **1899-12-30 00:00**, fraction = time of day
  (2000-01-01 12:00 = `36526.5`). Same numbers as .NET `DateTime.ToOADate()`/`FromOADate()`.
- ⚠️ OLE quirk for dates **before** 1899-12-30: the value is negative but the fraction is still
  the time of day counted **forward** (`-1.25` = 1899-12-29 **06:00**, not 18:00). Calendar
  conversion and arithmetic must follow .NET `FromOADate`/`ToOADate` semantics exactly
  (test against values dumped from C#), so date ± duration is done through a linear day count,
  not by adding to the raw double.
- Calendar conversion both ways (proleptic Gregorian `year, month, day, hour, minute, second`),
  arithmetic with `Measurement<TimeUnit>` (date ± duration, date − date → duration), ordering,
  text form ISO 8601 (`2000-01-01T12:00:00`).
- Helper conversion to/from astronomical Julian Date (`JD = OLE + 2415018.5`, valid for
  dates after 1899-12-30) — cheap and handy for astronomy formulas.
- Not needed by the calculator; deferred to phase 6, after the calculator (user, 2026-12-13).
