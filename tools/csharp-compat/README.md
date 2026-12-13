# Text compatibility check against the C# library

A development check, not part of the crate and not run by `cargo test` (it needs .NET on
Windows and the C# sources next to this repo). It verifies the requirement "Rust reads what C#
writes and C# reads what Rust writes" (`CLAUDE/PLAN0.md`, Decisions):

1. `cs` (C#, references `../../../../../Gehtsoft.Measurements`) writes, for every unit of the
   ported kinds and 6001 values, the `NF`, `ND`, `N0`, `N1`, `N2`, `N3`, `F3` strings. The
   values: random bit patterns, specials (±0, ±∞, NaN, extremes, subnormals), and **rounding
   boundaries** — exact ties (±i/2, ±i/4, ±i/8, ±i/16, which .NET rounds to even) and decimal
   ties that are not exact in binary (±(i + 0.5)/10^k, e.g. `1.2345`, `2.675`, where the stored
   value decides), i = 0…299, plus hand-picked cases.
2. `rs` (Rust) formats the same values and requires **identical** strings, parses every C#
   string (`NF` must come back bit-exact), and writes its own `NF` strings.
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

When a unit kind is added to the crate, add it to the `Gen`/`Check` dispatch in
`cs/Program.cs` and to the dispatch in `rs/src/main.rs`.

Last run 2026-12-13 (all 17 kinds, 155 units × 6001 values = 930 155 lines, 7 formats): no
format differences, every C# string read by Rust, every Rust string read by C#.
