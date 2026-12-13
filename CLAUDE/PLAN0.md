# PLAN0 — port Gehtsoft.Measurements to Rust

Written 2026-12-12. Baseline: C# **1.1.18 @ `bc3ce7c`** (565 tests, 17 unit enums, ~160 units).
The "Decisions" table was confirmed by the user; everything below it ("Design" onward) is
Claude's proposal, not yet reviewed in detail — raise deviations rather than treat it as settled.

## Decisions (confirmed by the user)

| Topic | Decision |
|---|---|
| Repository | Separate repo `Rust/measurements`, crate `gehtsoft-measurements` |
| Scope | **Everything** in the C# library except the items in "Not ported" below |
| Number type | `f64` only — `DecimalMeasurement<T>` is **not** ported |
| Cross-dimension operators (`Distance / Time → Velocity`) | **Not** added; the plain `MeasurementMath` functions (`kinetic_energy`, `velocity`, …) are ported as functions |
| Culture | Invariant only (no `CultureInfo`/`IFormatProvider` equivalents) |
| Time | New `TimeUnit` measurement (not in C#) for durations, `f64` value, base = second. Points in time as an `f64` day count "like Visual Basic" — exact form is an open question (see end) |
| JS / TypeScript | Measurements cross the JS boundary **as strings** (`"100yd"`); TS gets template-literal types generated from the unit tables, e.g. ``type DistanceString = `${number}${"m" \| "yd" \| …}` `` |

## Design

```rust
pub trait Unit: Copy + Eq + Hash + Debug + 'static {
    const BASE: Self;
    fn all() -> &'static [Self];
    fn name(self) -> &'static str;            // primary name, used by formatting
    fn names(self) -> &'static [&'static str]; // primary + alternates, used by parsing
    fn default_accuracy(self) -> u32;
    fn to_base(self, v: f64) -> f64;
    fn from_base(self, v: f64) -> f64;
}

#[derive(Clone, Copy, Debug)]
pub struct Measurement<U: Unit> { value: f64, unit: U }
pub type Distance = Measurement<DistanceUnit>;   // aliases for every kind
```

- **`define_units!` macro** (public, so consumers can declare their own unit enums — the C#
  "consumer-defined enums" extension point). One line per unit: name(s), default accuracy, and the
  conversion as `Base | Mul(f) | Div(f) | Add(f) | Sub(f) | SubFrom(f) | DivFactor(f) | Negate |
  Tan | Atan | Custom(to_fn, from_fn)` with an optional second op. It generates the enum, the
  `Unit` impl as `match` arms, and the parse table. Replaces `UnitAttribute`,
  `ConversionAttribute`, `CodeGenerator` and the reflection-based custom-type lookup.
- **API naming** (`in` is a Rust keyword): `Measurement::new(v, u)`, `.value()`, `.unit()`,
  `.value_in(u) -> f64`, `.to(u) -> Measurement`, `Measurement::convert(v, from, to)`,
  `Measurement::zero()`, `.abs()`, `.round(digits)`, `.sign()`, `Unit::new(v)` sugar
  (`DistanceUnit::Yard.new(100.0)`), `trait As { fn as_(self, u) }` for `100.0.as_(Yard)`.
- **Operators**: `+`/`-` (rhs converted into lhs unit), `*`/`/` by `f64` (both sides for `*`),
  `M / M → f64`, unary `-`. `PartialEq`/`PartialOrd` with the C# tolerance; **no** `Eq`/`Ord`/
  `Hash` (the tolerance is not transitive, and `HashMap` needs `Eq`). The C# 10-significant-digit
  hash quantization is not needed without `Hash`.
- **Parsing**: `FromStr` + `Measurement::parse(&str)`; returns `Result<_, ParseError>`.
  Port `TryParseInternal` literally (longest-suffix-with-retry). The numeric part needs a small
  hand-written .NET-compatible reader (leading/trailing whitespace, sign, `,` thousands, `.`,
  exponent) feeding `f64::from_str`.
- **Formatting**: `Display` = `"NF"`. `format(&self, "ND" | "NF" | "N<k>" | "F<k>" | "E<k>")`
  emulating .NET output (group separators for `N`, .NET exponent style `E+XX` for shortest
  round-trip outside `1e-5 ≤ |x| < 1e15`). Exact .NET compatibility is verified by golden data.
- **Serde** (feature `serde`, default on): serialize as the `"NF"` string, deserialize via parse
  — matches C# `MeasurementJsonConverter`. Port the opt-in compact converter too.
- **`MeasurementMath`** → free functions / methods: `sin`/`cos`/`tan` on angles,
  `asin`/`acos`/`atan` → angle, `sqrt`/`pow`/`abs`/`min`/`max`/`clamp`/`round`, and the
  cross-kind helpers (`kinetic_energy`, `velocity`, `acceleration`, `travel_time`,
  `distance_traveled`, `rectangle_area`, `rectangular_prism_volume`, `pressure`, `power`,
  `force`, `density`, `weight`) — durations as `Measurement<TimeUnit>` instead of `TimeSpan`.
- **Aggregation** (`MeasurementEnumerableExtensions`): `sum`/`average` over iterators (result in
  the first element's unit), via an extension trait.
- **TypeScript support** (feature `typescript`): a function that emits `.d.ts` text with one
  template-literal type per unit kind, generated from the unit tables, so the calculator's wasm
  package can ship it.
- `#![no_std]`-friendliness is **not** a goal; wasm32-unknown-unknown with std is enough, but
  `cargo check --target wasm32-unknown-unknown` runs from phase 1 on, so a dependency that does not
  build for wasm is caught immediately.

## Not ported

`DecimalMeasurement<T>` and its math; `UnitEnumValidator` + `UnitValidation*` (the macro makes
those mistakes impossible or a compile error; anything left is covered by unit tests); span/UTF-8
formatting interfaces (`fmt::Write` already writes without intermediate allocation); culture
handling; `[Obsolete]` members (e.g. `DensityUnit.OuncesPerCubicFeet` — it no longer parses in C#
either); generic-math operator interfaces.

## Verification

1. **Port the C# tests** (xUnit, `../../Gehtsoft.Measurements/Gehtsoft.Measurements.Test`):
   per-unit conversion tests, core-class, parse syntax, format, JSON, math, aggregation,
   consumer-defined units. Skip decimal, allocation and validator tests.
2. **Golden data from C#**: `tools/golden/` — a small .NET 8 console referencing the C# project by
   relative path. It dumps, for every kind, every `(from, to)` unit pair over a fixed value set,
   the `Convert` result as exact bits (`BitConverter.DoubleToInt64Bits`), plus parse and
   `ToString("NF"/"ND"/"N3")` samples. Committed as test data under `tests/golden/`.
   Acceptance: **bit-exact** for arithmetic-only conversions; ≤ 1 ulp where `tan`/`atan` is
   involved (libm differences); format strings identical.

## Phases

1. **Skeleton**: `Cargo.toml` (edition 2024, LGPL-2.1-or-later), `Unit` trait, `define_units!`,
   `Measurement<U>` core (construction, conversion, operators, comparison), `DistanceUnit` +
   `AngularUnit` + `TemperatureUnit` (covers every conversion op kind). Tests.
2. **Golden generator** (`tools/golden`, C#) and the golden test harness.
3. **Parse and format** (.NET-compatible number reader and `N`/`NF`/`ND` formatting) + golden.
4. **All 17 unit enums** + `TimeUnit` + `JulianDate`; full conversion golden passes.
5. **MeasurementMath, aggregation, serde (both converters)**, remaining ported tests.
6. **TypeScript `.d.ts` generator**; rustdoc; README; clippy/fmt clean.

Phase 1–4 are what `BallisticCalculator` needs to start; 5–6 can overlap with its early phases.
The `.d.ts` generator is exercised early by the calculator's JS vertical slice (its phase 0b).

## Open questions

- **Points in time.** The user asked for "Julian Date as a double, like Visual Basic". These are
  two different conventions: a VB/OLE `Date` is days since **1899-12-30** (fraction = time of
  day); a Julian Date is days since noon **4713 BC** (JD 2451545.0 = 2000-01-01 12:00 UTC). Confirm
  which one (or both, with conversions) before implementing. Nothing in the calculator needs it.
