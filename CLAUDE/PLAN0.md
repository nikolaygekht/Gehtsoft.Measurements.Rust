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
| Time | `TimeUnit` measurement for durations, `f64` value. Was Rust-only in 0.1.0 with the base **millisecond** (user 2026-12-13); since 0.1.1 it is the C# 1.1.19 `TimeUnit` (base **nanosecond**, see phase 7). Points in time: `OleDate` — OLE Automation date like VB6/Excel (days since 1899-12-30, time of day in the fraction), stored as .NET 100 ns ticks (user, 2026-12-14), the OLE double available through `value()`/`from_value()`; see "Points in time" below |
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
  `Infinity`/`-Infinity`/`NaN`. `E<k>`/`G<k>`/`R` added in phase 6 (see there); custom
  formats stay `Error::InvalidFormat`; the calculator only uses `NF` for files.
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
- **TypeScript support** — ✅ done early (2026-12-13, for the calculator's phase 0b):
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
handling; `[Obsolete]` members (e.g. `DensityUnit.OuncesPerCubicFeet`, `TemperatureUnit.Rankin` —
they no longer parse in C# either; `TemperatureUnit::Rankin` is a deprecated associated constant
for `Rankine`, so 0.1.0 code still compiles); generic-math operator interfaces; the C# 1.1.19
`TimeSpan` ↔ `Measurement<TimeUnit>` conversions (`ToMeasurement`, `ToDecimalMeasurement`,
`ToTimeSpan`: durations are `Measurement<TimeUnit>` here). (The other .NET numeric formats are **deferred**,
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
   - ✅ (2026-12-13) the 14 remaining C# enums (155 units in all 17 kinds; the 5
     `[Obsolete]` members not ported). Tables **generated** from the C# sources by a one-off
     script (not kept), C# doc slips fixed by hand (`AreaUnit` "units of volume", `Pound`
     "points", `SquareMinute` "square degree", …); C# names kept, `BTU` and `kWh` with an
     `allow`. Checks: `compare-unit-tables.js` 17/17, ported per-kind C# tests
     (`tests/kinds.rs`), conversion and text round trips for every kind (`for_every_kind!` in
     `tests/common`), `tools/csharp-compat` 930 155 lines × 7 formats, rounding boundaries included — Rust output character-identical
     to C#, both sides read each other's strings exactly.
   - ✅ (2026-12-13) `TimeUnit` (not in C#): base **millisecond** (user's
     decision; the C# calculator stores durations as `TimeSpan.TotalMilliseconds`), units
     `ns`, `µs`/`us`, `ms`, `s`, `min`, `h`, `d`; alias `Time`. Not in `tools/csharp-compat`
     (C# has no counterpart).
   - `OleDate`: moved to phase 6 (user, 2026-12-13), done there.
4. ✅ (2026-12-14) **MeasurementMath, aggregation, serde (both converters)**, remaining ported tests.
   **MeasurementMath** (`src/math.rs`): methods `sign` (NaN gives 1, as C#), `abs`, `sqrt`, `pow`,
   `min`/`max` (physical value; tie or NaN keeps `self`), `clamp` (`Result`: `Error::InvalidArgument`
   for min above max, the C# `ArgumentException`), `round(digits)` = .NET `Math.Round(double, int)`
   (`Result`, digits 0..=15; times 10^k, `round_ties_even`, divided back for magnitudes below 1e16 —
   so `2.675` gives `2.68` like .NET; checked **bit for bit** against 6848 .NET 8 results in
   `tests/data/dotnet-round.tsv`, written by a one-off console), `round_to_default_accuracy` (C#
   `Round()`), angle `sin`/`cos`/`tan`/`asin`/`acos`/`atan`; free functions in `math` (C# overloads
   renamed): `velocity`, `velocity_from_acceleration`, `acceleration`, `travel_time` (a
   `Measurement<TimeUnit>`: the exact quotient, not the C# `TimeSpan` ticks — deliberate),
   `distance_traveled`, `distance_traveled_with_acceleration`, `kinetic_energy`, `rectangle_area`,
   `rectangular_prism_volume` (the misspelled C# alias not ported), `pressure`, `power`, `force`,
   `density`, `weight`. **Aggregation**: `std::iter::Sum` for `Measurement<U>` and
   `&Measurement<U>` (the first element's unit; empty = zero of the base unit) and
   `math::AverageExt::average` (`Option`: `None` for an empty iterator, C# throws). `Error` got
   `InvalidArgument(String)`. Tests: `tests/math.rs` (31: the `double` parts of
   `MeasurementMathTest`, `CrossDimensionMathTest`, `AggregationTest`; `GenericMathTest` tests the
   operator interfaces, not ported).
   ✅ **Serde part done** (2026-12-13; for the calculator's phase 5), `src/serde_impl.rs`,
   feature `serde` (default on): a `Measurement` is written as its bare full-precision string
   (`"100yd"`, `Format::Full` — the C# `MeasurementJsonConverter` form, the only one written);
   reading accepts that string and also the default C# `System.Text.Json` object form
   `{"value":"100yd"}` (other properties ignored; binary formats read only the string). The unit
   enums of the crate are (de)serialized as their primary name (reading accepts alternative
   names, `"\""` for inches); for unit enums a consumer declares with `define_units!`,
   `#[serde(with = "gehtsoft_measurements::serde_unit")]` does the same. Tests:
   `tests/serde.rs` (port of the C# `JsonConverterTest`, the unit enums, the JSON round trip of
   every kind).
5. ✅ (2026-12-14) ~~TypeScript `.d.ts` generator~~ (done early, see Design); rustdoc; README; clippy/fmt
   clean. **README.md**: human-readable (what, examples, features, docs link, using it, C#
   compatibility, building, the family of repos, license); its Rust examples run as doctests
   (`ReadmeDoctests` in `lib.rs`). **Documentation site** (same setup as the calculator's phase 9):
   `doc/` (docgen 0.1.35, hand-written; `publish.bat` builds it into `docs/` for GitHub Pages,
   deterministic, `docs/** -text`): start page and license, the guide (getting started,
   measurements, text and formats, math, time and dates, JSON, own units, TypeScript and .NET
   helpers, differences from C#), one table per unit kind (`guide/units-tables.ds`, generated once
   from `Unit::units()`), the API reference (`doc/src/rust/`, written by a sub-agent: 14 class
   pages, 102 members). 0 errors, no unknown links, 153 pages; checked in Chrome.
6. ✅ (2026-12-14; originally deferred until after the calculator, done early on
   request) **More .NET formats and `OleDate`.**
   - **Formats** (`src/text.rs`, `src/number.rs`, `dotnet::{to_exponential, to_general}`):
     `Format::Exponential { decimals, lower_case }` (`"E<k>"`/`"e<k>"`, default 6) and
     `Format::General { digits, lower_case }` (`"G<k>"`/`"g<k>"`; `G`, `G0`, `R`, `R<k>` →
     `digits: 0`, the shortest round-trip text — .NET ignores the precision of `R`). Measured
     on .NET 8 (8.0.34): digits are the exact binary value rounded **half to even** for both
     (`E0` of 2.5 = `2E+000`, `E1` of 1.25 = `1.2E+000`, `G2` of 12.5 = `12`; 2.675 → `2.67`),
     i.e. Rust `{:.*e}`; a carry moves the exponent (`E2` of 9.9995 = `1.00E+001`, `G3` of 999.5
     = `1E+03`). `E`: mantissa `d.ddd`, exponent sign + at least 3 digits, no point for `E0`.
     `G<k>`: trailing zeros dropped, exponent form when the exponent **after rounding** is
     `>= k` or `< -4` (so `1E-05` but `0.0001`; `G1` of 9.5e-5 = `0.0001`), at least 2
     exponent digits; `G` alone uses the threshold `max(digits, 17)` (= `NF`). Precision up to
     999 999 999 (`E1000000000` is a `FormatException`); `E1000` gives all 751 exact digits of
     5e-324 then zeros, as Rust does — Rust's `format!` precision is capped at 800 digits
     (≥ 767, the most an `f64` has) and padded with zeros. `e`/`g`/`r` write a lower-case `e`.
     Custom (`0.00`, `#,##0`) and `C`/`P`/`D`/`X` stay `InvalidFormat`. `Display` unchanged.
     Checks: `writes_the_dotnet_exponential_format`, `…general_format_with_a_precision`,
     `huge_exponential_and_general_precisions_do_not_panic` (`src/number.rs`, expected strings
     from .NET 8), `format_strings` (`tests/text.rs`), and `tools/csharp-compat` with 18 formats
     (`E0 E3 E6 e3 G G3 g3 G7 G15 G17 R` added) and significant-digit ties/carries and G
     thresholds added to the values: 1 085 000 lines, zero differences, Rust reads every C#
     string (`NF`/`G`/`G17`/`R` bit-exact), C# reads every Rust `NF` string bit-exact.
   - **`OleDate`** (`src/oledate.rs`): .NET ticks inside (user, 2026-12-14), .NET 8
     `FromOADate`/`ToOADate`/`AddMilliseconds`/`TotalMilliseconds`/`FFFFFFF` text reproduced
     bit for bit; see "Points in time" for the design as built.

7. ✅ (2026-12-19) **C# 1.1.19** (`../../Gehtsoft.Measurements` `f03115f`; was 1.1.18 @ `bc3ce7c`),
   version **0.1.1** (breaking API changes, released as a patch version by the user's decision, 2026-12-19):
   - Any number of alternative names: `Variant: "w" | "W", 1 => Base;`; `UnitInfo.alternative_name:
     Option<&str>` → `alternative_names: &'static [&'static str]` (breaking), `UnitInfo::names()`,
     `Unit::alternative_names()`; `Unit::alternative_name()` = the first (C# `AlternativeName`).
     The compile-time uniqueness check covers every name. SI spellings `W`, `kW`, `MW`, `Pa`, `Wh`,
     `kWh` (+ `W·h`, `kW·h`) parse; `arcmin` parses as MOA; primary names unchanged.
   - New kinds `AreaDensityUnit` (alias `AreaDensity`) and `MomentumUnit` (`Momentum`); `TimeUnit`
     replaced by the C# table (base `Nanosecond`, `Week`, `sec`/`hr`/`day`/`week`, accuracy 3 —
     breaking: the base and the `ND` text changed). New units in existing kinds (kN, ozf, ksi,
     GPa, MJ, MWh, eV, kN·m, N·cm, ozf·in, rps, °/s, km/s, m/min, mm/s, µg, tr.lb, dwt, us.cwt,
     uk.cwt, dl, cl, hl, mm³, g/l, streck), appended in the C# order. `TemperatureUnit::Rankin` →
     `Rankine` (moved to the end, as C# appends it; `Rankin` a deprecated constant).
   - `math`: `area_density`, `weight_from_area_density`, `sectional_density`, `momentum`,
     `impulse`, `velocity_from_momentum` (C# overloads renamed as before).
   - Tests: `tests/units_1119.rs` (port of `Units1119Test` without the decimal and `TimeSpan`
     parts), `AngularTest` (360° = 1 turn = 6000 ths), `TemperatureTest` (`Rankine`), unit counts;
     `for_every_kind!` covers the 20 kinds. `tools/compare-unit-tables.js` reads both C# `[Unit]`
     forms and all alternatives: all 20 tables match. `tools/csharp-compat` (20 kinds, 201 units,
     1 407 000 lines): no differences either way.
   - Docs: README, the docgen site (unit tables regenerated from `Unit::units()`, two new kind
     pages, the math and `Unit`/`UnitInfo` reference), `docs/` rebuilt.

Phase 1–3 are what `BallisticCalculator` needs to start; 4–5 can overlap with its early phases;
6 comes after the calculator.
The `.d.ts` generator is exercised early by the calculator's JS vertical slice (its phase 0b).

## Points in time (decided 2026-12-12)

The user chose the **OLE Automation date** — the VB6/VBA/Excel/COM `Date` double (after
comparing it with the astronomical Julian Date, which starts days at noon from 4713 BC). Design:

- `OleDate`: whole part = days since **1899-12-30 00:00**, fraction = time of day
  (2000-01-01 12:00 = `36526.5`). Same numbers as .NET `DateTime.ToOADate()`/`FromOADate()`.
  **As built (phase 6) it does not store the `f64`**: it stores .NET **ticks** — an `i64`
  count of 100 ns since 0001-01-01T00:00, exactly `DateTime.Ticks` (user, 2026-12-14; it first
  held whole milliseconds since 1899-12-30). The raw double is not ordered before 1899-12-30
  (`-1.75` is later than `-1.25`, `-0.25` is the same instant as `0.25`), the ticks are, so
  `Eq`/`Ord`/`Hash` are derived and exact. The origin is the .NET one so that the .NET
  constants and conversions port literally (`DoubleDateOffset`, `OADateMinAsTicks`,
  `MaxTicks`, `DayOfWeek = (ticks / TicksPerDay + 1) % 7`) and `ticks()`/`from_ticks()`
  exchange values with C# `DateTime.Ticks` directly. `from_value(f64)` ports
  `DoubleDateToTicks` (`(long)(d * 86400000.0 ± 0.5)`, then `ms -= (ms % MsPerDay) * 2` for
  negatives — `-1.99999999999` lands on 1899-12-28, two days back, as in .NET), `value()` ports
  `TicksToOADate` (ticks → ms **truncated towards 1899-12-30**, so before that day a fraction of
  a millisecond moves the value one millisecond *later*: 1800-01-01T12:00:00.0009999 →
  `-36522.500000011576`; negative fix-up; `ms / 86400000.0`). So `from_value(d).value()` is
  .NET's `FromOADate(d).ToOADate()`.
- Range: **0100-01-01T00:00:00 … 9999-12-31T23:59:59.9999999** (`OleDate::MIN`/`MAX`, the
  ticks `OADateMinAsTicks` … `MaxTicks`), the dates `ToOADate` accepts. `from_value` requires
  `-657435 < d < 2958466` like .NET, and also rejects values .NET rounds to 0099-12-31 (within
  0.5 ms above −657435: .NET's `FromOADate` returns that `DateTime`, its own `ToOADate` then
  throws) — a deliberate deviation; values within 0.5 ms below 2958466 throw in .NET too.
- Arithmetic (measured on .NET 8.0.34): `date + Time`/`date - Time` (and
  `add_duration`/`sub_duration`) are .NET `AddMilliseconds(duration in ms)` (`AddUnits`):
  `(long)trunc(ms) * 10000 + (long)(frac(ms) * 10000)` — the fraction is **truncated** to
  100 ns, towards zero (2.675 ms, stored as 2.67499…, adds 26 749 ticks; 0.00005 ms adds 0);
  `|ms| > MaxMillis` (315 537 897 600 000), NaN, ±∞ and results beyond the range are errors
  (.NET: `ArgumentOutOfRangeException`; results before 0100-01-01, which .NET allows down to
  0001-01-01, are errors because `ToOADate` rejects them). They return `Result`, so `(date +
  d)?`. `date - date` (and `duration_since`) is a `Time` in milliseconds computed as .NET
  `TimeSpan.TotalMilliseconds`, `(double)ticks / 10000` — measured equal to it in 100 000 of
  100 000 random cases (`ticks * 0.0001` differs in 31 %); above 2^53 ticks it is not the exact
  quotient (1 ulp), deliberately, to match .NET.
- Components: `from_parts(year, month, day, hour, minute, second, millisecond)`,
  `from_date(y, m, d)` (validated, `Error::InvalidArgument`), accessors `year()`…`millisecond()`,
  `microsecond()`, `nanosecond()` (.NET `DateTime.Microsecond`/`Nanosecond`), `day_of_week()`
  (0 = Sunday, .NET `DayOfWeek`), `ticks()`/`from_ticks()`. Civil conversion: H. Hinnant's
  `days_from_civil`/`civil_from_days` (tested against a day-by-day walk of the whole range and
  against every .NET date in the dump).
- Text: `Display` = the .NET custom format `yyyy-MM-ddTHH:mm:ss.FFFFFFF` (ISO 8601 without a
  zone; the fraction of the second with up to 7 digits, trailing zeros dropped, and no point
  when it is zero: `2000-01-01T12:00:00`, `…:00.25`, `…:00.0000001`); character-identical to
  .NET for every date in the dump. `FromStr` reads `yyyy-MM-dd[(T|t| )HH:mm[:ss[.f{1,7}]]]`,
  no zone (an OLE date has none). Serde (feature `serde`): written as that string; read from
  the string, and in self-describing formats also from a number (the raw OLE value).
- Julian Date: `to_julian_date`/`from_julian_date` from the ticks (`JD = (ticks −
  DoubleDateOffset) / TicksPerDay + 2415018.5`), so equal to `OLE + 2415018.5` from 1899-12-30
  on and correct before it too; proleptic Gregorian (dates before 1582-10-15 differ from
  historical Julian-calendar dates); `f64` resolution ≈ 40 µs, so `from_julian_date` rounds to
  whole milliseconds (a millisecond-aligned date round-trips exactly).
- Verified bit for bit against .NET 8: `tests/data/oledate.tsv` (written by `tools/csharp-compat`
  `cs oledate`, fixed seed, 556 KB): 2779 raw values (specials, range ends with their
  neighbouring doubles, ±0.5 ms ties around whole days, negative fractions, random) → ticks,
  text, day of week, `ToOADate`; 850 dates as ticks (leap/century years,
  1899-12-28…1900-03-01, 1582-10-04/15, range ends, each also ±1/9999/−5000 ticks, random) →
  text, `ToOADate`; 1848 `AddMilliseconds` (whole, fractional, negative, huge, NaN/±∞, to and
  past both range ends); 297 `TotalMilliseconds`. Checked in `tests/oledate.rs`.
- ⚠️ OLE quirk for dates **before** 1899-12-30: the value is negative but the fraction is still
  the time of day counted **forward** (`-1.25` = 1899-12-29 **06:00**, not 18:00). Calendar
  conversion and arithmetic must follow .NET `FromOADate`/`ToOADate` semantics exactly
  (test against values dumped from C#), so date ± duration is done through a linear day count,
  not by adding to the raw double.
- Calendar conversion both ways (proleptic Gregorian `year, month, day, hour, minute, second`),
  arithmetic with `Measurement<TimeUnit>` (date ± duration, date − date → duration), ordering,
  text form ISO 8601 (`2000-01-01T12:00:00`).
- Helper conversion to/from astronomical Julian Date (`JD = OLE + 2415018.5`, valid for
  dates after 1899-12-30) — cheap and handy for astronomy formulas. (As built: from the linear
  count, valid over the whole range, see above.)
- Not needed by the calculator; deferred to phase 6 (user, 2026-12-13); done 2026-12-14.
