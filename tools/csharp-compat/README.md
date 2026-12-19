# Text compatibility check against the C# library

A development check, not part of the crate and not run by `cargo test` (it needs .NET on
Windows and the C# sources next to this repo). It verifies the requirement "Rust reads what C#
writes and C# reads what Rust writes" (`CLAUDE/PLAN0.md`, Decisions):

1. `cs` (C#, references `../../../../../Gehtsoft.Measurements`) writes, for every unit of the
   ported kinds and 7000 values, the strings of 18 formats: `NF`, `ND`, `N0`, `N1`, `N2`, `N3`,
   `F3`, `E0`, `E3`, `E6`, `e3`, `G`, `G3`, `g3`, `G7`, `G15`, `G17`, `R` (the list `Formats`
   in `cs/Program.cs`, `FORMATS` in `rs/src/main.rs`). The values: random bit patterns,
   specials (±0, ±∞, NaN, extremes, subnormals), and **rounding boundaries** — exact ties
   (±i/2, ±i/4, ±i/8, ±i/16, which .NET rounds to even) and decimal ties that are not exact in
   binary (±(i + 0.5)/10^k, e.g. `1.2345`, `2.675`, where the stored value decides),
   i = 0…299; for `E`/`G` ties and carries at a number of significant digits ((i + 0.5)·10^k
   and (i + 0.5)·2^k for i = 1, 9, 12, 99, …, 9999999) and the powers of ten 1e-7…1e22 with
   their neighbours (the `G` exponent-form thresholds); plus hand-picked cases.
2. `rs` (Rust) formats the same values and requires **identical** strings, parses every C#
   string (`NF`, `G`, `G17`, `R` must come back bit-exact), and writes its own `NF` strings.
3. `cs check` parses the Rust strings with the C# library and requires the same bits and unit.

Run from `measurements/` (PowerShell; `$d` is any scratch folder, the files are ~60 MB):

```powershell
$d = "$env:TEMP\measurements-compat"; New-Item -ItemType Directory -Force $d | Out-Null
dotnet run --project tools/csharp-compat/cs -c Release -- gen "$d\cs-out.tsv"
wsl -d Ubuntu-24.04 --exec bash -lc 'cd /mnt/d/develop/components/BusinessSpecificComponents/BallisticCalculator.Rust/measurements/tools/csharp-compat/rs && CARGO_TARGET_DIR=$HOME/.cache/bsc-rust/csharp-compat cargo run -q --release -- /mnt/<drive>/<path of $d>'
dotnet run --project tools/csharp-compat/cs -c Release -- check "$d\rs-out.tsv"
```

`dotnet run ... -- grammar` prints how .NET reads the number-grammar cases used in the
`src/number.rs` unit tests.

`dotnet run ... -- oledate tests/data/oledate.tsv` regenerates the .NET `DateTime.FromOADate` /
`ToOADate` / `Ticks` / `AddMilliseconds` / `TimeSpan.TotalMilliseconds` /
`ToString("yyyy-MM-ddTHH:mm:ss.FFFFFFF")` dump that `tests/oledate.rs` checks `OleDate` against
bit for bit (fixed seed, so the output does not change between runs; columns described in
`cs/OleDate.cs`).

When a unit kind is added to the crate, add it to the `Gen`/`Check` dispatch in
`cs/Program.cs` and to the dispatch in `rs/src/main.rs`.

Last run 2026-12-19 against C# 1.1.19 (all 20 kinds, 201 units × 7000 values = 1 407 000 lines,
18 formats):
no format differences, every C# string read by Rust (the four round-trip formats bit-exact),
every Rust `NF` string read by C# bit-exact.
