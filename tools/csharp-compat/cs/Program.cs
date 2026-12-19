using System.Globalization;
using Gehtsoft.Measurements;

// The C# half of the text compatibility check, see ../README.md.
//
// gen <file>:     kind \t unit name \t value bits \t one column per format in Formats   (C# output)
// check <file>:   kind \t unit name \t value bits \t text                 (Rust output, parsed by C#)
// grammar:        prints how .NET reads the number-grammar cases of src/number.rs tests
// oledate <file>: dumps DateTime.FromOADate/ToOADate results for tests/data/oledate.tsv
//
// When unit kinds are added on the Rust side, add them to `Gen` calls and `Check` dispatch here
// and to the dispatch in ../rs/src/main.rs.
var inv = CultureInfo.InvariantCulture;
// the order of the columns of `gen`; ../rs/src/main.rs has the same list
string[] Formats = { "NF", "ND", "N0", "N1", "N2", "N3", "F3", "E0", "E3", "E6", "e3", "G", "G3", "g3", "G7", "G15", "G17", "R" };

if (args[0] == "oledate")
{
    using var w = new StreamWriter(args[1]) { NewLine = "\n" };
    OleDate.Dump(w);
    return;
}

if (args[0] == "grammar")
{
    string[] texts = { "1", "1.", ".5", "-.5", "+1.5", "1,234.5", "1,,2", "1,", "1e3", "1E+3", "1.e-3", " \t1.5\r\n ",
        "1\0\0", "1e400", "1e-400", "1e99999999999999999999", "0e99999999999999999999", "-Infinity", " infinity ",
        "+Infinity", "NaN", "-nan", "-0",
        "", " ", ".", "-", "+-1", "--1", "- 1", ",1", "1.2.3", "1e", "1e+", "1 2", "1x", "0x10", "1_000", "inf",
        "nan1", "1\0 " };
    foreach (var t in texts)
    {
        bool ok = double.TryParse(t, NumberStyles.Float | NumberStyles.AllowThousands, inv, out double v);
        string shown = t.Replace("\0", "\\0").Replace("\t", "\\t").Replace("\r", "\\r").Replace("\n", "\\n");
        Console.WriteLine($"[{shown}] -> {(ok ? v.ToString("R", inv) + (double.IsNegative(v) ? " (neg)" : "") : "FAIL")}");
    }
    Console.WriteLine($"N: {1234.5678.ToString("N", inv)}  F: {1234.5678.ToString("F", inv)}  n3: {1234.5678.ToString("n3", inv)}  f1: {1234.5678.ToString("f1", inv)}");
    Console.WriteLine($"-0 N2: {(-0.0).ToString("N2", inv)}  -0.001 N2: {(-0.001).ToString("N2", inv)}  1.25 N1: {1.25.ToString("N1", inv)}  0.125 N2: {0.125.ToString("N2", inv)}  2.5 N0: {2.5.ToString("N0", inv)}");
    return;
}
if (args[0] == "gen")
{
    using var w = new StreamWriter(args[1]);
    var values = Values();
    Gen<AccelerationUnit>(w, values);
    Gen<AngularUnit>(w, values);
    Gen<AreaUnit>(w, values);
    Gen<AreaDensityUnit>(w, values);
    Gen<DensityUnit>(w, values);
    Gen<DistanceUnit>(w, values);
    Gen<EnergyUnit>(w, values);
    Gen<ForceUnit>(w, values);
    Gen<GasConsumptionUnit>(w, values);
    Gen<MomentumUnit>(w, values);
    Gen<PowerUnit>(w, values);
    Gen<PressureUnit>(w, values);
    Gen<RotationalSpeedUnit>(w, values);
    Gen<SolidAngularUnit>(w, values);
    Gen<TemperatureUnit>(w, values);
    Gen<TimeUnit>(w, values);
    Gen<TorqueUnit>(w, values);
    Gen<VelocityUnit>(w, values);
    Gen<VolumeUnit>(w, values);
    Gen<WeightUnit>(w, values);
    Console.WriteLine($"generated {values.Count} values per unit");
}
else
{
    int total = 0, bad = 0;
    foreach (var line in File.ReadLines(args[1]))
    {
        var f = line.Split('\t');
        bool ok = f[0] switch
        {
            nameof(AccelerationUnit) => Check<AccelerationUnit>(f),
            nameof(AngularUnit) => Check<AngularUnit>(f),
            nameof(AreaUnit) => Check<AreaUnit>(f),
            nameof(AreaDensityUnit) => Check<AreaDensityUnit>(f),
            nameof(DensityUnit) => Check<DensityUnit>(f),
            nameof(DistanceUnit) => Check<DistanceUnit>(f),
            nameof(EnergyUnit) => Check<EnergyUnit>(f),
            nameof(ForceUnit) => Check<ForceUnit>(f),
            nameof(GasConsumptionUnit) => Check<GasConsumptionUnit>(f),
            nameof(MomentumUnit) => Check<MomentumUnit>(f),
            nameof(PowerUnit) => Check<PowerUnit>(f),
            nameof(PressureUnit) => Check<PressureUnit>(f),
            nameof(RotationalSpeedUnit) => Check<RotationalSpeedUnit>(f),
            nameof(SolidAngularUnit) => Check<SolidAngularUnit>(f),
            nameof(TemperatureUnit) => Check<TemperatureUnit>(f),
            nameof(TimeUnit) => Check<TimeUnit>(f),
            nameof(TorqueUnit) => Check<TorqueUnit>(f),
            nameof(VelocityUnit) => Check<VelocityUnit>(f),
            nameof(VolumeUnit) => Check<VolumeUnit>(f),
            nameof(WeightUnit) => Check<WeightUnit>(f),
            _ => false,
        };
        total++;
        if (!ok && ++bad <= 20)
            Console.WriteLine($"MISMATCH: {line}");
    }
    Console.WriteLine($"C# parsed {total} Rust strings, {bad} mismatch(es)");
}

bool Check<T>(string[] f) where T : Enum
{
    long bits = long.Parse(f[2], NumberStyles.HexNumber);
    double expected = BitConverter.Int64BitsToDouble(bits);
    if (!Measurement<T>.TryParse(inv, f[3], out Measurement<T> m))
        return false;
    if (Measurement<T>.GetUnitName(m.Unit) != f[1])
        return false;
    return double.IsNaN(expected) ? double.IsNaN(m.Value) : BitConverter.DoubleToInt64Bits(m.Value) == bits;
}

void Gen<T>(StreamWriter w, List<double> values) where T : Enum
{
    string kind = typeof(T).Name;
    foreach (var (unit, name) in Measurement<T>.GetUnitNames())
        foreach (var v in values)
        {
            var m = new Measurement<T>(v, unit);
            w.WriteLine(string.Join("\t", new[] { kind, name, BitConverter.DoubleToInt64Bits(v).ToString("X16") }
                .Concat(Formats.Select(f => m.ToString(f, inv)))));
        }
}

static List<double> Values()
{
    var values = new List<double> {
        0.0, -0.0, 1, -1, 0.1, 1.0 / 3, 2.0 / 3, 123.456, 1e-5, 1e-4, 9.999999999999999e-5, 1e14, 1e15,
        999999999999999.9, 1234567890123456.8, 123456789012345680.0, 1e21, 1e22, 1e23, double.MaxValue,
        -double.MaxValue, 2.2250738585072014E-308, double.Epsilon, -double.Epsilon, 2.220446049250313e-16,
        Math.PI, double.PositiveInfinity, double.NegativeInfinity, double.NaN,
        1.25, 0.125, 2.5, -2.5, 0.0005, 1.0005, 1234.5, 1234.5678, -1234.5678, 0.5, 1.5,
        // rounding boundaries checked by hand against .NET 8
        1.2345, 1.23456, 1.2346, 2.675, 3.5, 0.0625, 0.375, 1.005, 1.015, 0.285, -1.2345, -2.675,
    };
    // E/G: ties and carries at a number of significant digits (exact: i + 0.5 for i < 2^52;
    // decimal: (i + 0.5) * 10^k), and the thresholds of the G exponent form
    foreach (double i in new[] { 1.0, 9, 12, 99, 123, 999, 1234, 9999, 12345, 99999, 123456, 999999, 1234567, 9999999, 99999999999999 })
        for (int k = -8; k <= 8; k++)
        {
            values.Add((i + 0.5) * Math.Pow(10, k));
            values.Add(-(i + 0.5) * Math.Pow(10, k));
            values.Add((i + 0.5) * Math.Pow(2, k));
        }
    for (int k = -7; k <= 22; k++)
    {
        double p = double.Parse("1e" + k, CultureInfo.InvariantCulture);
        values.Add(p);
        values.Add(Math.BitDecrement(p));
        values.Add(Math.BitIncrement(p));
        values.Add(p * 0.99995);
        values.Add(p * 9.9995);
        values.Add(-p * 0.9995);
    }
    // Rounding boundaries in bulk, for N0…N3:
    // - exact ties (binary fractions ending in 5 in decimal): ±i/2, ±i/4, ±i/8, ±i/16
    // - near ties (decimal ties that are not exact in binary, so the stored value decides):
    //   ±(i + 0.5) / 10^k
    for (int i = 0; i < 300; i++)
    {
        foreach (double d in new[] { 2.0, 4.0, 8.0, 16.0 })
        {
            values.Add(i / d);
            values.Add(-i / d);
        }
        foreach (double p in new[] { 10.0, 100.0, 1000.0, 10000.0 })
        {
            values.Add((i + 0.5) / p);
            values.Add(-(i + 0.5) / p);
        }
    }
    ulong state = 0x9E3779B97F4A7C15;
    while (values.Count < 7000)
    {
        state ^= state >> 12; state ^= state << 25; state ^= state >> 27;
        double v = BitConverter.Int64BitsToDouble((long)(state * 0x2545F4914F6CDD1D));
        if (double.IsFinite(v))
        {
            values.Add(v);
            values.Add(Math.Log2(Math.Abs(v)) * 1.2345678901234567);
            // decimal-looking values of ordinary magnitude, where N3/F3 hit midpoints
            values.Add(Math.Round(Math.Log2(Math.Abs(v)) * 1000.0) / 8000.0);
        }
    }
    return values;
}
