# The documentation

The documentation site of gehtsoft-measurements, written by hand in the `.ds` format of
Gehtsoft's docgen (0.1.35, NuGet package `Gehtsoft.Build.DocGen` from the Gehtsoft MyGet feed, see
`NuGet.config`). The same setup as the ballistic calculator's `doc/` (see its `README.md` for
the `.ds` rules learned there).

## Building

Needs the .NET SDK (8 or newer); runs on Windows (or anywhere the SDK runs).

```bat
doc.bat          :: dotnet build project.proj /t:MakeDoc             -> doc/dst/
publish.bat      :: dotnet build project.proj /t:MakeDoc;PublishDoc  -> doc/dst/ and ../docs/
```

`../docs/` is committed and served by GitHub Pages (Settings → Pages → "Deploy from a branch",
branch `main`, folder `/docs`). Run `publish.bat` after changing the sources or the API and commit
`docs/` with them. The build is deterministic.

## Sources (`src/`)

| File / folder | Content |
|---|---|
| `index.ds` | the start page, the license, the `units` group |
| `guide/guide.ds` | the guide: getting started, measurements, text and formats, math, time and dates, JSON, own units, TypeScript and .NET helpers, differences from C# |
| `guide/units-tables.ds` | one article per unit kind (`units.<kind>`): every unit, its names, accuracy and conversion |
| `rust/` | the API reference (keys `rust.*`) |

`guide/units-tables.ds` was generated once from the unit tables of the crate (`Unit::units()`) by
a throwaway program; when a unit is added or changed, edit the table by hand (or regenerate it
the same way). The other files are written by hand; keep them in step with the code.

Checks before publishing: the build prints no `warning: the link ... points to unknown key`; no
duplicate keys (`grep -rhE '^    @key=' src | sort | uniq -d`).
