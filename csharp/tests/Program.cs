// Plain console tests; no test package. Run from the repository root:
//   dotnet run --project csharp/tests -- <native results file>
// The exit code is 0 when all pass and 1 on the first failure.

using System.Diagnostics;
using System.Globalization;
using System.Text.RegularExpressions;
using RiceMath.AstroObs;

internal static class Program
{
    // Functions of the header that have no C# method, each with its reason. It is empty:
    // csharp/README.md says that every function can be called.
    private static readonly HashSet<string> Excluded = [];

    private static int Main(string[] args)
    {
        try
        {
            if (args.Length == 1 && args[0] == "--probe")
            {
                Console.WriteLine(AstroObsLib.Version());
                return 0;
            }

            NumberFormCoverage();
            Coverage();
            AirmassFormulas();
            DustAndSpectra();
            Fixtures();
            if (args.Length > 0)
            {
                NativeReplay(args[0]);
            }

            Uncertain.PlainCallsStayUnambiguous();
            Uncertain.ReplayReference();
            Uncertain.VarianceAndCorrelation();
            Uncertain.NearLimitWarning();
            Uncertain.Errors();
            Errors();
            SettingsTests.Run();
            Threads();
            Loader();
            Console.WriteLine("csharp tests: all passed");
            return 0;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine("csharp tests: FAILED: " + error);
            return 1;
        }
    }

    private static void AirmassFormulas()
    {
        int rows = 0;
        foreach (string line in File.ReadAllLines("tests/data/airmass_formulas.tsv"))
        {
            if (line.StartsWith('#')) continue;
            string[] p = line.Split('\t');
            double z = double.Parse(p[1], CultureInfo.InvariantCulture) * Math.PI / 180.0;
            double want = double.Parse(p[2], CultureInfo.InvariantCulture);
            (Func<double, double> f, Func<float, float> g) = p[0] switch
            {
                "airmass_young_irvine" => (new Func<double, double>(AstroObsLib.AirmassYoungIrvine), new Func<float, float>(AstroObsLib.AirmassYoungIrvine)),
                "airmass_hardie" => (new Func<double, double>(AstroObsLib.AirmassHardie), new Func<float, float>(AstroObsLib.AirmassHardie)),
                "airmass_rozenberg" => (new Func<double, double>(AstroObsLib.AirmassRozenberg), new Func<float, float>(AstroObsLib.AirmassRozenberg)),
                "airmass_kasten_young" => (new Func<double, double>(AstroObsLib.AirmassKastenYoung), new Func<float, float>(AstroObsLib.AirmassKastenYoung)),
                "airmass_young" => (new Func<double, double>(AstroObsLib.AirmassYoung), new Func<float, float>(AstroObsLib.AirmassYoung)),
                "airmass_pickering" => (new Func<double, double>(AstroObsLib.AirmassPickering), new Func<float, float>(AstroObsLib.AirmassPickering)),
                _ => throw new InvalidOperationException("unknown " + p[0]),
            };
            Check(Math.Abs(f(z) - want) <= 1e-12 * Math.Max(Math.Abs(want), 1.0), line);
            Check(Math.Abs(g((float)z) - want) <= 1e-4 * Math.Max(Math.Abs(want), 1.0), "single " + line);
            rows++;
        }

        Check(rows == 111, "rows " + rows);
        bool thrown = false;
        try
        {
            AstroObsLib.AirmassHardie(double.NaN);
        }
        catch (AstroObsException)
        {
            thrown = true;
        }

        Check(thrown, "NaN zenith must throw");
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string name)
    {
        return string.Concat(name.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
    }

    private static double Parse(string value)
    {
        return value switch
        {
            "nan" => double.NaN,
            "inf" => double.PositiveInfinity,
            "-inf" => double.NegativeInfinity,
            _ => double.Parse(value, CultureInfo.InvariantCulture),
        };
    }

    private static T[] Cast<T>(double[] values, Func<double, T> convert)
    {
        return values.Select(convert).ToArray();
    }

    // Calls a function by C name. A fixture row lists the arguments; a native row has the
    // slice lengths first (wire form).
    private static double[] Invoke(string name, double[] v, bool single, bool wire)
    {
        switch (name)
        {
            case "langley_fit":
                {
                    int length = wire ? (int)v[0] : v.Length / 2;
                    int start = wire ? 1 : 0;
                    double[] x = v[start..(start + length)];
                    double[] y = v[(start + length)..];
                    if (single)
                    {
                        LineFitF32 fit = AstroObsLib.LangleyFit(Cast(x, d => (float)d), Cast(y, d => (float)d));
                        return [fit.Slope, fit.Intercept];
                    }

                    LineFit fit64 = AstroObsLib.LangleyFit(x, y);
                    return [fit64.Slope, fit64.Intercept];
                }

            case "magnitude_total":
                return single
                    ? [AstroObsLib.MagnitudeTotal(Cast(v, d => (float)d))]
                    : [AstroObsLib.MagnitudeTotal(v)];
            case "ozone_cross_section_interpolated":
            case "ozone_optical_depth_from_table":
                {
                    int nx = (int)v[0];
                    int ny = (int)v[1];
                    double[] x = v[2..(2 + nx)];
                    double[] y = v[(2 + nx)..(2 + nx + ny)];
                    double[] s = v[(2 + nx + ny)..];
                    bool table = name == "ozone_optical_depth_from_table";
                    if (single)
                    {
                        float[] fx = Cast(x, d => (float)d);
                        float[] fy = Cast(y, d => (float)d);
                        return table
                            ? [AstroObsLib.OzoneOpticalDepthFromTable(fx, fy, (float)s[0], (float)s[1])]
                            : [AstroObsLib.OzoneCrossSectionInterpolated(fx, fy, (float)s[0])];
                    }

                    return table
                        ? [AstroObsLib.OzoneOpticalDepthFromTable(x, y, s[0], s[1])]
                        : [AstroObsLib.OzoneCrossSectionInterpolated(x, y, s[0])];
                }

            default:
                return Dispatch.Scalar(name, single, v);
        }
    }

    // Given the dust and spectrum methods, when called, then identities hold and a bad selector is an error.
    private static void DustAndSpectra()
    {
        Check(Math.Abs(AstroObsLib.DustExtinctionRatio(0, 1.0 / 1.82, 3.1) - 1.0) < 1e-12, "CCM ratio at x = 1.82");
        double k = AstroObsLib.DustExtinctionCoefficient(0, 0.55, 3.1);
        Check(Math.Abs(AstroObsLib.DustExtinctionMagnitude(0, 0.55, 3.1, 0.3) - (k * 0.3)) < 1e-12, "magnitude");
        double z = AstroObsLib.RedshiftFromVelocity(2, 1000.0);
        Check(Math.Abs(AstroObsLib.VelocityFromRedshift(2, z) - 1000.0) < 1e-9, "velocity round trip");
        double air = AstroObsLib.AirWavelengthFromVacuum(0, 5500.0);
        Check(Math.Abs(AstroObsLib.VacuumWavelengthFromAir(0, air) - 5500.0) < 1e-3, "air round trip");
        try
        {
            _ = AstroObsLib.DustExtinctionRatio(99, 0.55, 3.1);
            Check(false, "unknown curve accepted");
        }
        catch (AstroObsException)
        {
        }
    }

    private static bool DeferredNumberForm(string name, HashSet<string> names, HashSet<string> generated)
    {
        int end = name.LastIndexOf('_');
        return end > 0 && generated.Contains(name)
            && name[(end + 1)..] is "f32" or "ratio" or "i64" && names.Contains(name[..end]);
    }

    // Given generated forms, when coverage filters them, then existing bindings stay checked.
    private static void NumberFormCoverage()
    {
        var names = new HashSet<string> { "airmass", "airmass_f32", "airmass_ratio", "airmass_i64",
            "dust_extinction_ratio", "stellar", "stellar_f32", "orphan_i64" };
        var generated = new HashSet<string> { "airmass_ratio", "airmass_i64", "stellar_f32", "orphan_i64" };
        foreach (string name in new[] { "airmass_ratio", "airmass_i64", "stellar_f32" })
        {
            Check(DeferredNumberForm(name, names, generated), "number form not deferred: " + name);
        }

        foreach (string name in new[] { "airmass", "airmass_f32", "dust_extinction_ratio", "orphan_i64" })
        {
            Check(!DeferredNumberForm(name, names, generated), "binding hidden: " + name);
        }
    }

    // Given the header, when coverage runs, then every C function has its method or a named reason.
    private static void Coverage()
    {
        string header = File.ReadAllText("capi/include/ricemath_astroobs.h");
        string page = File.ReadAllText("csharp/README.md");
        var names = Regex.Matches(header + File.ReadAllText("capi/include/ricemath_astroobs_settings.h"),
            @"rm_astroobs_(\w+)\(")
            .Select(m => m.Groups[1].Value).ToHashSet();
        var generated = Regex.Matches(File.ReadAllText("capi/include/number_forms.inc"), @"rm_astroobs_(\w+)\(")
            .Select(m => m.Groups[1].Value).ToHashSet();
        var type = typeof(AstroObsLib);
        int count = 0;
        foreach (Match m in Regex.Matches(header, @"rm_astroobs_(\w+)\(([^;]*)\);"))
        {
            string name = m.Groups[1].Value;
            // The forms of this language come with its own task.
            if (DeferredNumberForm(name, names, generated))
            {
                Check(page.Contains("the forms of this language come with its own task", StringComparison.Ordinal),
                    "undocumented number forms deferral");
                continue;
            }

            count++;
            if (name is "version" or "error_kind" or "error_kind_name")
            {
                Check(type.GetMethod(Pascal(name)) != null, "missing method: " + name);
                continue;
            }

            bool single = name.EndsWith("_f32", StringComparison.Ordinal);
            string baseName = single ? name[..^4] : name;
            if (Excluded.Contains(baseName))
            {
                Check(page.Contains("`" + Pascal(baseName) + "`", StringComparison.Ordinal), "no reason: " + name);
                continue;
            }

            string[] parms = m.Groups[2].Value.Split(", ");
            var expected = new List<Type>();
            foreach (string p in parms[..^2])
            {
                if (p.StartsWith("size_t ", StringComparison.Ordinal))
                {
                    continue;
                }

                if (p.StartsWith("int32_t ", StringComparison.Ordinal))
                {
                    expected.Add(typeof(int));
                    continue;
                }

                bool slice = p.Contains('*');
                expected.Add(slice
                    ? (single ? typeof(ReadOnlySpan<float>) : typeof(ReadOnlySpan<double>))
                    : (single ? typeof(float) : typeof(double)));
            }

            var method = type.GetMethod(Pascal(baseName), expected.ToArray());
            Check(method != null, "missing or wrong signature: " + name);
            Type result = baseName == "langley_fit"
                ? (single ? typeof(LineFitF32) : typeof(LineFit))
                : (single ? typeof(float) : typeof(double));
            Check(method!.ReturnType == result, "result type: " + name);
            Check(page.Contains("### " + Pascal(baseName) + "\n", StringComparison.Ordinal), "undocumented: " + name);
        }

        Check(count > 100, "empty header");
        Console.WriteLine("coverage: " + count + " C functions");
    }

    // Given generated fixtures, when both lanes replay, then results stay within the bounds and errors match.
    private static void Fixtures()
    {
        int count = 0;
        foreach (string file in new[] { "values.tsv", "values_f32.tsv", "seeing.tsv", "seeing_f32.tsv" })
        {
            bool single = file.Contains("f32", StringComparison.Ordinal);
            foreach (string line in File.ReadAllLines(Path.Combine("tests/fixtures", file)))
            {
                if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal)
                    || string.IsNullOrWhiteSpace(line))
                {
                    continue;
                }

                string[] c = line.Split('\t');
                double[] a = c[2..10].Where(s => s != "-").Select(Parse).ToArray();
                try
                {
                    double[] values = Invoke(c[0], a, single, false);
                    Check(c[10] == "-", "expected error: " + line);
                    double got = values[c[1] == "intercept" ? 1 : 0];
                    double expected = double.Parse(c[11], CultureInfo.InvariantCulture);
                    double bound = double.Parse(c[13], CultureInfo.InvariantCulture)
                        * Math.ScaleB(1.0, single ? -23 : -52) * double.Parse(c[12], CultureInfo.InvariantCulture);
                    Check(Math.Abs(got - expected) <= bound, "bound: " + line + " got " + got);
                    if (c[14] != "-")
                    {
                        double x = double.Parse(c[14], CultureInfo.InvariantCulture);
                        Check(Math.Abs(got - x) <= bound + Math.Abs(x - expected), "second bound: " + line);
                    }
                }
                catch (AstroObsException e)
                {
                    Check(c[10] != "-", "unexpected error: " + line + ": " + e.Message);
                    string[] error = c[10].Split(':');
                    var kind = error[0] == "InvalidInput" ? AstroObsErrorKind.InvalidInput : AstroObsErrorKind.NoValue;
                    Check(e.Kind == kind, line);
                    if (error.Length == 2)
                    {
                        Check(e.Field == error[1], line);
                    }
                }

                count++;
            }
        }

        Check(count > 3000, "missing fixtures");
        Console.WriteLine("fixture replay: " + count + " rows");
    }

    // Given native outcomes of the C library, when replayed, then bits, kind, argument and field agree.
    private static void NativeReplay(string path)
    {
        string source = File.ReadAllText("wasm/src/lib.rs");
        string registry = source.Split("pub const FUNCTION_NAMES:", 2)[1].Split("];", 2)[0];
        var names = Regex.Matches(registry, "\"([a-z_0-9]+)\"").Select(m => m.Groups[1].Value).ToList();
        string[] lines = File.ReadAllLines(path);
        Check(lines[^1] == "END " + (lines.Length - 1), "native stream incomplete");
        var covered = new HashSet<string>();
        foreach (string line in lines[..^1])
        {
            string[] c = line.Split('\t');
            string name = names[int.Parse(c[2], CultureInfo.InvariantCulture)];
            bool single = c[1] == "f32";
            double[] args = c[4] == "-"
                ? []
                : c[4].Split(',').Select(h => BitConverter.UInt64BitsToDouble(Convert.ToUInt64(h, 16))).ToArray();
            int status = int.Parse(c[6], CultureInfo.InvariantCulture);
            try
            {
                double[] values = Invoke(name, args, single, true);
                Check(status == 0, "expected native error: " + line);
                string[] bits = c[5].Split(',');
                Check(values.Length == bits.Length, line);
                for (int i = 0; i < values.Length; i++)
                {
                    Check(BitConverter.DoubleToUInt64Bits(values[i]) == Convert.ToUInt64(bits[i], 16), "bits: " + line);
                }
            }
            catch (AstroObsException e)
            {
                Check(status != 0 && e.Kind == AstroObsLib.ErrorKind(status), "native kind: " + line);
                Check(e.Argument == (status / 256) - 1, "native argument: " + line);
                Check((e.Field.Length == 0 ? "-" : e.Field) == c[7], "native field: " + line);
            }

            covered.Add(name + c[1]);
        }

        Check(covered.Count == names.Count * 2, "native coverage incomplete");
        Console.WriteLine("native replay: " + (lines.Length - 1) + " rows, equal bits");
    }

    // Given rejected input, when a method is called, then the exception has the kind and fields and the process lives.
    private static void Errors()
    {
        var e = Assert<AstroObsException>(() => AstroObsLib.AirmassPlaneParallel(-1.0));
        Check(e.Kind == AstroObsErrorKind.InvalidInput && e.Argument == 0, e.Message);
        Check(e.Field == "zenith" && e.Reason.Length > 0, e.Message);
        Check(e.Message.Contains("InvalidInput", StringComparison.Ordinal) && e.Message.Contains("zenith", StringComparison.Ordinal), e.Message);

        var f = Assert<AstroObsException>(() => AstroObsLib.LangleyFit([1.0, 2.0], [3.0]));
        Check(f.Field == "magnitude" && f.Argument == 2, f.Message);
        Check(f.Set == 0 && f.Expected == 0 && f.Found == 0 && f.Index == 0, f.Message);

        // An empty slice reaches C with a valid pointer and gives an error of C, not a crash.
        Assert<AstroObsException>(() => AstroObsLib.MagnitudeTotal(ReadOnlySpan<double>.Empty));
        Check(AstroObsLib.AirmassPlaneParallel(0.0) == 1.0, "no recovery after an error");
        Check(AstroObsLib.Version().Length > 0, "empty version");
        Check(AstroObsLib.ErrorKind(257) == AstroObsErrorKind.InvalidInput, "kind helper");
        Check(AstroObsLib.ErrorKindName(257).Length > 0, "kind name helper");
        Console.WriteLine("errors: kind, argument, field and recovery");
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T error)
        {
            return error;
        }

        throw new InvalidOperationException("no exception " + typeof(T).Name);
    }

    // Given four callers, when they overlap, then results and errors stay correct.
    private static void Threads()
    {
        using var barrier = new Barrier(4);
        var tasks = new List<Task>();
        for (int t = 0; t < 4; t++)
        {
            double zenith = (t + 1) * 0.2;
            double expected = AstroObsLib.AirmassSpherical(zenith, 758.0);
            tasks.Add(Task.Factory.StartNew(
                () =>
                {
                    barrier.SignalAndWait(TimeSpan.FromSeconds(5));
                    for (int i = 0; i < 200; i++)
                    {
                        Check(BitConverter.DoubleToInt64Bits(AstroObsLib.AirmassSpherical(zenith, 758.0))
                            == BitConverter.DoubleToInt64Bits(expected), "thread result");
                        Check(AstroObsLib.MagnitudeTotal([1f, 2f]) == AstroObsLib.MagnitudeSum(1f, 2f), "thread slice");
                        Errors();
                    }
                },
                TaskCreationOptions.LongRunning));
        }

        Task.WaitAll(tasks.ToArray());
        Console.WriteLine("threads: four concurrent callers passed");
    }

    // Given a wrong environment variable, when a fresh process calls the library, then the message names it.
    private static void Loader()
    {
        string self = typeof(Program).Assembly.Location;
        var start = new ProcessStartInfo(Environment.ProcessPath!) { RedirectStandardError = true, RedirectStandardOutput = true };
        start.ArgumentList.Add(self);
        start.ArgumentList.Add("--probe");
        start.Environment["RICEMATH_ASTRO_OBS_LIB"] = "/nonexistent/none.so";
        using var process = Process.Start(start)!;
        string text = process.StandardError.ReadToEnd() + process.StandardOutput.ReadToEnd();
        process.WaitForExit();
        Check(process.ExitCode != 0, "probe should fail with a wrong variable");
        Check(text.Contains("RICEMATH_ASTRO_OBS_LIB", StringComparison.Ordinal) && text.Contains("ricemath_astro_obs_capi", StringComparison.Ordinal),
            "loader message: " + text);
        Console.WriteLine("loader: failure names the variable and the file");
    }
}
