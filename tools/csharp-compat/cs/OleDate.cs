using System.Globalization;

// `oledate <file>`: what .NET 8 DateTime.FromOADate / ToOADate / AddMilliseconds / subtraction
// give, for tests/data/oledate.tsv (read by tests/oledate.rs). Fixed seed: the output is the
// same on every run. Doubles are written as their bits (X16), some followed by the "R" text;
// dates as their Ticks and as text in the format Iso below.
//
// value \t d bits \t d \t FromOADate(d).Ticks or the exception \t its text \t day of week \t its ToOADate() bits or the exception
// date  \t ticks \t text \t ToOADate() bits or the exception \t day of week
// add   \t start ticks \t milliseconds bits \t milliseconds \t AddMilliseconds(ms).Ticks or the exception \t its text \t its ToOADate() bits or the exception
// diff  \t a ticks \t b ticks \t (b - a).TotalMilliseconds bits
// (a column that does not apply is "-")
static class OleDate
{
    static readonly CultureInfo Inv = CultureInfo.InvariantCulture;
    const string Iso = "yyyy-MM-ddTHH:mm:ss.FFFFFFF";
    const double MillisPerDay = 86400000.0;

    static string Hex(double d) => BitConverter.DoubleToInt64Bits(d).ToString("X16");
    static string Bits(double d) => Hex(d) + "\t" + d.ToString("R", Inv);

    static string ToOA(DateTime t)
    {
        try { return Hex(t.ToOADate()); }
        catch (Exception e) { return e.GetType().Name; }
    }

    static ulong state = 0x9E3779B97F4A7C15;
    static ulong Next() { state ^= state >> 12; state ^= state << 25; state ^= state >> 27; return state * 0x2545F4914F6CDD1D; }
    static double Uniform() => (Next() >> 11) * (1.0 / (1UL << 53));
    static long Range(long min, long max) => min + (long)(Next() % (ulong)(max - min + 1));

    static readonly long MinTicks = new DateTime(100, 1, 1).Ticks;
    static readonly long MaxTicks = DateTime.MaxValue.Ticks;

    public static void Dump(TextWriter w)
    {
        var values = new List<double> {
            0.0, -0.0, 0.25, -0.25, 0.5, -0.5, 0.75, -0.75, 1, -1, 1.25, -1.25, 1.5, -1.5, 1.75, -1.75, 2, -2,
            -1.99999999999, -1.999999999, -0.999999999999, 1.999999999999, -0.99999999, 0.99999999,
            59, 60, 61, 36526.5, -36522.5, 2958465.5, 2958465, -657434, -657434.5, -657433.75,
            Math.BitDecrement(-657434.0), Math.BitIncrement(-657434.0), -657434.99999999, -657434.999999999,
            -657434.9999999999, -657434.99999999417, -657434.99999999424, Math.BitIncrement(-657435.0), -657435.0,
            Math.BitDecrement(-657435.0), 2958466.0, Math.BitDecrement(2958466.0), Math.BitIncrement(2958466.0),
            2958465.9999999, 2958465.99999999, 2958465.999999, 2958465.9999999940, 2958465.9999999945,
            double.NaN, double.PositiveInfinity, double.NegativeInfinity, double.Epsilon, -double.Epsilon,
            double.MaxValue, -double.MaxValue, 1e-9, -1e-9, 1e300, -1e300,
        };
        // half-millisecond ties around whole days: n ± (k + 0.5) ms, and the neighbouring doubles
        foreach (double n in new[] { -657434.0, -657000, -36522, -1000, -2, -1, 0, 1, 2, 1000, 36526, 2958000, 2958465 })
            foreach (double k in new[] { 0.0, 1, 2, 499, 999, 43199999, 86399998, 86399999, Range(0, 86399999), Range(0, 86399999) })
            {
                foreach (double d in new[] { n + (k + 0.5) / MillisPerDay, n - (k + 0.5) / MillisPerDay, n + k / MillisPerDay })
                {
                    values.Add(d);
                    values.Add(Math.BitIncrement(d));
                    values.Add(Math.BitDecrement(d));
                }
            }
        // random raw values: over the whole range, and around the epoch where the sign changes
        for (int i = 0; i < 400; i++)
            values.Add(-657435.0 + Uniform() * (2958466.0 + 657435.0));
        for (int i = 0; i < 200; i++)
            values.Add((Uniform() - 0.5) * 2000.0);
        for (int i = 0; i < 100; i++)
            values.Add((Uniform() - 0.5) * 4.0);

        // calendar dates: leap years, century years, the epoch, the range ends, Gregorian reform;
        // also with sub-millisecond ticks, which ToOADate truncates (towards 1899-12-30)
        var dates = new List<DateTime>();
        int[][] ymd = {
            new[] { 100, 1, 1 }, new[] { 100, 2, 28 }, new[] { 100, 3, 1 }, new[] { 104, 2, 29 }, new[] { 400, 2, 29 },
            new[] { 1582, 10, 4 }, new[] { 1582, 10, 15 }, new[] { 1600, 2, 29 }, new[] { 1700, 2, 28 }, new[] { 1700, 3, 1 },
            new[] { 1800, 2, 28 }, new[] { 1800, 3, 1 }, new[] { 1899, 12, 28 }, new[] { 1899, 12, 29 }, new[] { 1899, 12, 30 },
            new[] { 1899, 12, 31 }, new[] { 1900, 1, 1 }, new[] { 1900, 2, 28 }, new[] { 1900, 3, 1 }, new[] { 1970, 1, 1 },
            new[] { 2000, 1, 1 }, new[] { 2000, 2, 29 }, new[] { 2000, 3, 1 }, new[] { 2004, 2, 29 }, new[] { 2100, 2, 28 },
            new[] { 2100, 3, 1 }, new[] { 2026, 12, 14 }, new[] { 9996, 2, 29 }, new[] { 9999, 12, 31 },
        };
        foreach (var d in ymd)
            foreach (var (h, mi, s, ms) in new[] { (0, 0, 0, 0), (6, 0, 0, 0), (12, 0, 0, 0), (18, 0, 0, 0), (23, 59, 59, 999), (0, 0, 0, 1) })
            {
                var t = new DateTime(d[0], d[1], d[2], h, mi, s, ms);
                dates.Add(t);
                foreach (long extra in new long[] { 1, 9999, -5000 })
                    if (t.Ticks + extra >= 0 && t.Ticks + extra <= MaxTicks)
                        dates.Add(t.AddTicks(extra));
            }
        dates.Add(new DateTime(99, 12, 31, 23, 59, 59, 999));
        dates.Add(new DateTime(MinTicks - 1));
        dates.Add(new DateTime(1, 1, 1, 0, 0, 0, 0));
        dates.Add(DateTime.MaxValue);
        for (int i = 0; i < 100; i++)
            dates.Add(new DateTime(Range(MinTicks, MaxTicks)));
        for (int i = 0; i < 50; i++)
            dates.Add(new DateTime(Range(new DateTime(1899, 1, 1).Ticks, new DateTime(1901, 1, 1).Ticks)));

        foreach (var t in dates)
        {
            w.WriteLine($"date\t{t.Ticks}\t{t.ToString(Iso, Inv)}\t{ToOA(t)}\t{(int)t.DayOfWeek}");
            if (t.Year >= 100)
                values.Add(t.ToOADate());
        }

        foreach (var d in values)
        {
            string ticks, text = "-", dow = "-", back = "-";
            try
            {
                var t = DateTime.FromOADate(d);
                ticks = t.Ticks.ToString(Inv);
                text = t.ToString(Iso, Inv);
                dow = ((int)t.DayOfWeek).ToString(Inv);
                back = ToOA(t);
            }
            catch (Exception e) { ticks = e.GetType().Name; }
            w.WriteLine($"value\t{Bits(d)}\t{ticks}\t{text}\t{dow}\t{back}");
        }

        // arithmetic: AddMilliseconds(double) keeps the fraction to 100 ns (truncated)
        var starts = new List<long> {
            MinTicks, MinTicks + 1, MinTicks + 9999, MaxTicks, MaxTicks - 9999,
            DateTime.FromOADate(-657433.75).Ticks, DateTime.FromOADate(-1.25).Ticks, DateTime.FromOADate(-1.75).Ticks,
            DateTime.FromOADate(-0.5).Ticks, DateTime.FromOADate(0).Ticks, DateTime.FromOADate(0).Ticks - 1,
            DateTime.FromOADate(1.25).Ticks, DateTime.FromOADate(36526.5).Ticks + 1234567, DateTime.FromOADate(2958465.5).Ticks,
        };
        for (int i = 0; i < 30; i++)
            starts.Add(Range(MinTicks, MaxTicks));
        double maxMillis = 315537897600000.0;
        foreach (var start in starts)
        {
            var t0 = new DateTime(start);
            var steps = new List<double> {
                0, 1, -1, 43200000, -43200000, 86400000, -86400000, 86399999, -86400001,
                0.00005, -0.00005, 0.0001, -0.0001, 0.00019999, 0.3, -0.3, 0.1 + 0.2, 2.675, -2.675, 1.99999, -1.00005,
                1e-20, 123456789.123456789, -987654321.987654321,
                maxMillis, -maxMillis, Math.BitDecrement(maxMillis), 315537897599999.9, 1e15, -1e15,
                double.NaN, double.PositiveInfinity, double.NegativeInfinity,
                Range(-1000000000000, 1000000000000), Range(-400000000, 400000000),
                (Uniform() - 0.5) * 2e12, (Uniform() - 0.5) * 2e3, (Uniform() - 0.5) * 2e-2,
                (MaxTicks - start) / 10000.0, (MaxTicks - start) / 10000.0 + 0.0001,
                (MinTicks - start) / 10000.0, (MinTicks - start) / 10000.0 - 0.0001,
            };
            foreach (var ms in steps)
            {
                string ticks, text = "-", back = "-";
                try
                {
                    var t = t0.AddMilliseconds(ms);
                    ticks = t.Ticks.ToString(Inv);
                    text = t.ToString(Iso, Inv);
                    back = ToOA(t);
                }
                catch (Exception e) { ticks = e.GetType().Name; }
                w.WriteLine($"add\t{start}\t{Bits(ms)}\t{ticks}\t{text}\t{back}");
            }
        }
        for (int i = 0; i < 300; i++)
        {
            long a = starts[(int)(Next() % (ulong)starts.Count)], b = starts[(int)(Next() % (ulong)starts.Count)];
            if (i % 3 == 0)
                b = a + Range(-100000000, 100000000);
            if (b < MinTicks || b > MaxTicks)
                continue;
            double diff = (new DateTime(b) - new DateTime(a)).TotalMilliseconds;
            w.WriteLine($"diff\t{a}\t{b}\t{Hex(diff)}");
        }
    }
}
