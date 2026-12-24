// Tests of the measured overloads. Run from the repository root.

using System.Globalization;
using System.Reflection;
using RiceMath.AstroObs;

internal static class Uncertain
{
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

    private static MethodInfo Find(string name, Type parameter)
    {
        return typeof(AstroObsLib).GetMethods().Single(m =>
            m.Name == name && m.GetParameters().Length > 0 && m.GetParameters().All(p => p.ParameterType == parameter));
    }

    // Given plain calls with double and float arguments, when they are compiled and run, then they
    // compile without a cast and keep the plain result type.
    internal static void PlainCallsStayUnambiguous()
    {
        double a = AstroObsLib.AirmassPlaneParallel(0.5);
        float b = AstroObsLib.AirmassPlaneParallel(0.5f);
        double c = AstroObsLib.AirmassSpherical(0.5, 750.0);
        float d = AstroObsLib.AirmassSpherical(0.5f, 750.0f);
        double e = AstroObsLib.ZenithDistance(0.1, 0.2, 0.3);
        float f = AstroObsLib.ZenithDistance(0.1f, 0.2f, 0.3f);
        Check(a > 1.0 && b > 1.0f && c > 1.0 && d > 1.0f && e > 0.0 && f > 0.0f, "plain calls");
        Check(Math.Abs(a - b) < 1e-6, "double and float agree");
    }

    // Given the reference table, when the overloads run with exact inputs, then Value has the bits of
    // the plain result, StdDev is 0 and the gradient agrees with the table.
    internal static void ReplayReference()
    {
        var seen = new HashSet<string>();
        foreach (string line in File.ReadLines("tests/data/uncertain_reference.tsv"))
        {
            if (line.Length == 0 || line[0] == '#')
            {
                continue;
            }

            string[] c = line.Split('\t');
            int n = int.Parse(c[1], CultureInfo.InvariantCulture);
            double[] v = Enumerable.Range(0, n).Select(i => double.Parse(c[2 + i], CultureInfo.InvariantCulture)).ToArray();
            double[] g = Enumerable.Range(0, n).Select(i => double.Parse(c[10 + i], CultureInfo.InvariantCulture)).ToArray();
            string method = Pascal(c[0]);
            var result = (MeasuredResult)Find(method, typeof(Measured))
                .Invoke(null, v.Select(x => (object)Measured.Exact(x)).ToArray())!;
            double plain = (double)Find(method, typeof(double)).Invoke(null, v.Select(x => (object)x).ToArray())!;
            Check(BitConverter.DoubleToInt64Bits(result.Value) == BitConverter.DoubleToInt64Bits(plain), c[0] + ": value bits");
            Check(result.StdDev == 0.0, c[0] + ": std_dev of exact inputs");
            double tiny = Math.Max(1e-30, g.Max(w => Math.Abs(w)) * 1e-14);
            for (int i = 0; i < n; i++)
            {
                Check(Math.Abs(result.Gradient[i] - g[i]) <= (1e-9 * Math.Abs(g[i])) + tiny, c[0] + ": gradient " + i);
            }

            seen.Add(c[0]);
        }

        Check(seen.Count > 40, "the table has most functions");
    }

    // Given measured inputs, when the output is calculated, then its variance is the sum over i and j
    // of g[i] g[j] u[i] u[j] r[i][j]; the overload without a matrix has an identity matrix.
    internal static void VarianceAndCorrelation()
    {
        var zenith = new Measured(0.5, 0.01);
        var ratio = new Measured(750.0, 5.0);
        var r = AstroObsLib.AirmassSpherical(zenith, ratio);
        double expected = Math.Sqrt(Math.Pow(r.Gradient[0] * 0.01, 2) + Math.Pow(r.Gradient[1] * 5.0, 2));
        Check(Math.Abs(r.StdDev - expected) <= 1e-12 * expected, "independent variance");
        Check(r.Warnings.Count == 0, "no warning inside the range");

        double[] corr = [1.0, 1.0, 1.0, 1.0];
        var linked = AstroObsLib.AirmassSphericalPropagate([0.5, 750.0], [0.01, 5.0], corr);
        double sum = Math.Abs((linked.Gradient[0] * 0.01) + (linked.Gradient[1] * 5.0));
        Check(Math.Abs(linked.StdDev - sum) <= 1e-12 * sum, "fully correlated variance");
        Check(BitConverter.DoubleToInt64Bits(linked.Value) == BitConverter.DoubleToInt64Bits(r.Value), "same value bits");
    }

    // Given a nominal value within 2 standard deviations of its limit, when the call runs, then the
    // full result comes with a near_limit warning that names the input; a value outside is an error.
    internal static void NearLimitWarning()
    {
        var r = AstroObsLib.AirmassPlaneParallel(new Measured(0.0, 0.01));
        Check(r.Warnings.Count == 1 && r.Warnings[0].Kind == "near_limit" && r.Warnings[0].Input == "zenith", "warning");
        Check(r.ToString().Contains("near_limit (zenith)", StringComparison.Ordinal), "ToString shows the warning");
        Check(r.IsAvailable, "available");
        try
        {
            AstroObsLib.AirmassPlaneParallel(Measured.Exact(-1.0));
            throw new InvalidOperationException("no error for a value outside the range");
        }
        catch (AstroObsException error)
        {
            Check(error.Kind == AstroObsErrorKind.InvalidInput && error.Field == "zenith", "outside the range");
        }
    }

    // Given a std_dev that is negative, infinite or NaN, or an array of the wrong length, when the call
    // runs, then it throws the exception of the binding.
    internal static void Errors()
    {
        foreach (double bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            try
            {
                _ = new Measured(1.0, bad);
                throw new InvalidOperationException("accepted std_dev " + bad);
            }
            catch (AstroObsException error)
            {
                Check(error.Kind == AstroObsErrorKind.InvalidInput && error.Field == "std_dev", "std_dev named");
            }
        }

        try
        {
            AstroObsLib.AirmassSphericalPropagate([0.5], [0.0, 0.0]);
            throw new InvalidOperationException("accepted a short array");
        }
        catch (AstroObsException error)
        {
            Check(error.Kind == AstroObsErrorKind.InvalidLength, "length kind");
        }

        try
        {
            AstroObsLib.AirmassPlaneParallelPropagate([0.5], [0.0], [2.0]);
            throw new InvalidOperationException("accepted a bad correlation");
        }
        catch (AstroObsException error)
        {
            Check(error.Kind == AstroObsErrorKind.InvalidInput && error.Field == "corr", "corr named");
        }
    }
}
